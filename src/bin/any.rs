#![cfg_attr(
    not(test),
    deny(
        clippy::arithmetic_side_effects,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::string_slice,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

use anything::rational::DisplaySpec;
use because::Context as _;
use clap::Parser;
use codespan_reporting::diagnostic::{Diagnostic, Label};
use codespan_reporting::files::{Files, SimpleFiles};
use codespan_reporting::term;
use codespan_reporting::term::termcolor::{ColorChoice, StandardStream};
use num::One;
use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(because::Error)]
struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
enum Message {
    #[message("opening database")]
    OpeningDatabase,
    #[message("parsing query")]
    ParsingQuery,
    #[message("writing output")]
    WritingOutput,
    #[cfg(feature = "self-update")]
    #[message("looking for a newer release of any")]
    CheckingForUpdate,
    #[cfg(feature = "self-update")]
    #[message("updating any")]
    Updating,
}

#[derive(Debug, because::Source)]
enum Source {
    Io(io::Error),
    Database(anything::DbError),
    Query(anything::Error),
    Files(codespan_reporting::files::Error),
    #[cfg(feature = "self-update")]
    Update(reinstallme::reinstall::Error),
}

/// The version of `any`, which a release build is given through
/// `ANYTHING_VERSION`.
const VERSION: &str = match option_env!("ANYTHING_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

/// Calculate everything and nothing with perfect precision.
#[derive(Debug, Parser)]
#[command(name = "any", version = VERSION)]
struct Opts {
    /// Describe the looked up components in the expression.
    #[arg(long)]
    describe: bool,
    /// Show the exact fractional result.
    #[arg(long)]
    exact: bool,
    /// Dump syntax tree.
    #[arg(long)]
    syntax: bool,
    /// Replace this `any` with its latest release, and exit.
    #[cfg(feature = "self-update")]
    #[arg(long)]
    self_update: bool,
    /// With --self-update, install the latest release even if it isn't newer.
    #[cfg(feature = "self-update")]
    #[arg(long, requires = "self_update")]
    force: bool,
    /// The query to run.
    query: Vec<String>,
}

fn main() -> ExitCode {
    let opts = Opts::parse_from(arguments(std::env::args_os()));

    if let Err(error) = pretty_env_logger::try_init() {
        let _ = writeln!(io::stderr(), "Error: initializing logging: {error}");
        return ExitCode::FAILURE;
    }

    match run(opts) {
        Ok(code) => code,
        Err(error) => {
            // Unlike `eprintln!`, this does not panic if stderr is closed.
            let _ = writeln!(io::stderr(), "Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Sort the arguments into options and the query, so that a query can start
/// with a `-`, as in `any -40 °C to °F` or `any -pi`.
///
/// Options are the arguments which start with `--`, and `-h` and `-V`.
/// Everything else, and everything after a `--`, is part of the query.
fn arguments(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut args = args.into_iter();
    let mut options = Vec::new();
    let mut query = Vec::new();

    options.extend(args.next());

    while let Some(arg) = args.next() {
        if arg == "--" {
            query.extend(args.by_ref());
            break;
        }

        let is_option = arg
            .to_str()
            .is_some_and(|arg| arg.starts_with("--") || matches!(arg, "-h" | "-V"));

        if is_option {
            options.push(arg);
        } else {
            query.push(arg);
        }
    }

    options.push(OsString::from("--"));
    options.extend(query);
    options
}

/// Run `any`, which fails if anything in the query was an error.
fn run(opts: Opts) -> Result<ExitCode, Error> {
    #[cfg(feature = "self-update")]
    if opts.self_update {
        self_update(opts.force)?;
        return Ok(ExitCode::SUCCESS);
    }

    let mut out = StandardStream::stdout(ColorChoice::Auto);

    let query = opts.query.join(" ");

    let db = anything::Db::open().context(Message::OpeningDatabase)?;

    let mut files = SimpleFiles::new();
    let id = files.add("<in>", query);

    let config = codespan_reporting::term::Config::default();

    let options = anything::Options::default();
    let mut descriptions = Vec::new();

    let options = if opts.describe {
        options.describe()
    } else {
        options
    };

    let source = files.source(id).context(Message::ParsingQuery)?;
    let parsed = anything::parse(source).context(Message::ParsingQuery)?;

    if opts.syntax {
        parsed.emit(&mut out).context(Message::WritingOutput)?;
    }

    let mut code = ExitCode::SUCCESS;

    for value in anything::query(&parsed, &db, options, &mut descriptions) {
        match value {
            Ok(value) => {
                write_value(&mut out, &value, opts.exact).context(Message::WritingOutput)?;
            }
            Err(e) => {
                code = ExitCode::FAILURE;
                let message = format!("{e:#}");
                let labels = vec![Label::primary(id, e.range()).with_message(&message)];
                let diagnostic = Diagnostic::error()
                    .with_message(message)
                    .with_labels(labels);
                term::emit_to_io_write(&mut out, &config, &files, &diagnostic)
                    .context(Message::WritingOutput)?;
            }
        }
    }

    write_descriptions(&mut out, &db, descriptions).context(Message::WritingOutput)?;

    Ok(code)
}

/// Replace the running `any` with the latest release on GitHub.
#[cfg(feature = "self-update")]
fn self_update(force: bool) -> Result<(), Error> {
    use reinstallme::reinstall::{Check, Event, Reporter, Update};

    let reporter = Reporter::new(|event| {
        if let Event::Downloading { version, .. } = event {
            let _ = writeln!(io::stderr(), "Downloading any {version}");
        }
    });

    // Releases are archives named after the package, with `any` in them.
    let update = Update::new("anything", "udoprog/anything", VERSION)
        .binary("any")
        .force(force)
        .reporter(reporter);

    let mut out = io::stdout();

    match update.check().context(Message::CheckingForUpdate)? {
        Check::UpToDate { current, .. } => {
            writeln!(out, "any {current} is up to date").context(Message::WritingOutput)?;
        }
        Check::Available(pending) => {
            let (from, to) = (pending.current().to_owned(), pending.latest().to_owned());
            pending.install().context(Message::Updating)?;
            writeln!(out, "Updated any from {from} to {to}").context(Message::WritingOutput)?;
        }
    }

    Ok(())
}

fn write_value(out: &mut StandardStream, value: &anything::Numeric, exact: bool) -> io::Result<()> {
    if exact {
        if !value.value.denom().is_one() {
            write!(out, "{}/{}", value.value.numer(), value.value.denom())?;
        } else {
            write!(out, "{}", value.value.numer())?;
        }
    } else {
        let mut spec = DisplaySpec::default();

        spec.limit = 12;
        spec.exponent_limit = 12;
        spec.show_continuation = true;

        write!(out, "{}", value.value.display(&spec))?;
    }

    if value.unit.has_numerator() {
        write!(out, " ")?;
    }

    let disp = value.unit.display(!value.value.is_one());
    writeln!(out, "{disp}")?;

    Ok(())
}

fn write_descriptions(
    out: &mut StandardStream,
    db: &anything::Db,
    descriptions: Vec<anything::Description>,
) -> io::Result<()> {
    if !descriptions.is_empty() {
        writeln!(out, "# Description of constants used (--describe):")?;

        for description in descriptions {
            match description {
                anything::Description::Constant(query, c) => {
                    write!(out, "{:?} => {}", query, c.description)?;

                    if let Some(s) = c.source.and_then(|id| db.get_source(id)) {
                        if let Some(url) = &s.url {
                            write!(out, " ({}) <{}>", s.description, url)?;
                        } else {
                            write!(out, "({})", s.description)?;
                        }
                    }

                    writeln!(out)?;
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(args: &[&str]) -> Vec<String> {
        let args = args.iter().map(OsString::from);
        let args = arguments(args);
        args.into_iter()
            .map(|arg| arg.into_string().unwrap())
            .collect()
    }

    #[test]
    fn queries_starting_with_a_dash() {
        assert_eq!(
            sorted(&["any", "-40 °C", "to", "°F", "--exact"]),
            ["any", "--exact", "--", "-40 °C", "to", "°F"]
        );
        assert_eq!(
            sorted(&["any", "-5", "+", "3"]),
            ["any", "--", "-5", "+", "3"]
        );
        assert_eq!(sorted(&["any", "-V"]), ["any", "-V", "--"]);
        assert_eq!(
            sorted(&["any", "--describe", "--", "--exact"]),
            ["any", "--describe", "--", "--exact"]
        );
    }
}
