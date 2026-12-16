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
use codespan_reporting::diagnostic::{Diagnostic, Label};
use codespan_reporting::files::{Files, SimpleFiles};
use codespan_reporting::term;
use codespan_reporting::term::termcolor::{ColorChoice, StandardStream};
use num::One;
use std::io::{self, Write};
use std::process::ExitCode;
use structopt::StructOpt;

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
}

#[derive(Debug, because::Source)]
enum Source {
    Io(io::Error),
    Database(anything::DbError),
    Query(anything::Error),
    Files(codespan_reporting::files::Error),
}

#[derive(Debug, StructOpt)]
#[structopt(
    name = "any",
    about = "Calculate everything and nothing with perfect precision."
)]
struct Opts {
    /// Describe the looked up components in the expression.
    #[structopt(long)]
    describe: bool,
    /// Show the exact fractional result.
    #[structopt(long)]
    exact: bool,
    /// Dump syntax tree.
    #[structopt(long)]
    syntax: bool,
    /// The query to run.
    query: Vec<String>,
}

fn main() -> ExitCode {
    let opts = Opts::from_args();

    if let Err(error) = pretty_env_logger::try_init() {
        let _ = writeln!(io::stderr(), "Error: initializing logging: {error}");
        return ExitCode::FAILURE;
    }

    match run(opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Unlike `eprintln!`, this does not panic if stderr is closed.
            let _ = writeln!(io::stderr(), "Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(opts: Opts) -> Result<(), Error> {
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

    for value in anything::query(&parsed, &db, options, &mut descriptions) {
        match value {
            Ok(value) => {
                write_value(&mut out, &value, opts.exact).context(Message::WritingOutput)?;
            }
            Err(e) => {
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
