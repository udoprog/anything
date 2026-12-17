use wasm_bindgen_futures::{JsFuture, spawn_local};
use yew::prelude::*;

use sockel::{Button, ButtonVariant, Cluster, Gap, Stack, TabItem, Tabs};

use crate::{GITHUB, class};

const INSTALL: &str = "curl -fsSL https://udoprog.github.io/anything/install.sh | sh";
const CARGO: &str = "cargo install --locked anything";

/// Colours are custom properties, which `style/_index.scss` sets.
const HERO: &str = include_str!("../art/hero.svg");

struct Demo {
    tab: &'static str,
    title: &'static str,
    about: &'static str,
    transcript: &'static str,
    chapter: (&'static str, &'static str),
}

/// Sessions taken from the manual's chapters, which explain them. Their output
/// is that of `any`.
const DEMOS: &[Demo] = &[
    Demo {
        tab: "Units",
        title: "Units that know each other",
        about: "Write quantities the way you would say them. any converts between units of the same kind, and works out the units of what you calculate.",
        transcript: r#"> any 3dl to m^3
0.0003 m³

> any 100 km/h to m/s
27.777777777777… m/s

> any 6 ft + 2 in to cm
187.96 cm

> any 3N / 10kg
0.3 m/s²"#,
        chapter: ("units", "Units"),
    },
    Demo {
        tab: "Facts",
        title: "Facts are numbers too",
        about: "The population of every country, the mass of every planet and more are built in. Ask for one in a few words, and calculate with it.",
        transcript: r#"> any population sweden
10551519

> any earth mass / moon mass
81.271052924644…

> any 1 au / speed of light to min
8.316746397269… min"#,
        chapter: ("facts", "Facts"),
    },
    Demo {
        tab: "Precision",
        title: "Exact, every digit of it",
        about: "Arithmetic is done on fractions, so nothing is rounded along the way. When an answer has more digits than fit, you are told.",
        transcript: r#"> any 0.1 + 0.2
0.3

> any 1 / 7
0.142857142857…

> any --exact 1 / 7
1/7

> any '2^100'
1.267650600228…e30"#,
        chapter: ("calculating#perfect-precision", "Perfect precision"),
    },
    Demo {
        tab: "Temperatures",
        title: "Degrees that add up",
        about: "Celsius and Fahrenheit don't start at zero, and converting between them takes care of that.",
        transcript: r#"> any 20 °C to °F
68 °F

> any -40 °C to °F
-40 °F

> any 300 K to °C
26.85 °C"#,
        chapter: ("units#temperatures", "Temperatures"),
    },
    Demo {
        tab: "Sources",
        title: "Know what went into it",
        about: "Ask any to describe an answer, and it names every fact that it used, and where that fact comes from.",
        transcript: r#"> any --describe population finland / population world
0.000692213478206…
# Description of constants used (--describe):
"population world" => Population of World in 2023 (Population data from the UN) <https://population.un.org/wpp/>
"population finland" => Population of Finland in 2023 (Population data from the UN) <https://population.un.org/wpp/>"#,
        chapter: (
            "facts#finding-the-fact-you-mean",
            "Finding the fact you mean",
        ),
    },
    Demo {
        tab: "Mistakes",
        title: "Wrong questions get pointed out",
        about: "Adding meters to seconds is an error, not a number. any shows you where a query went wrong instead of guessing.",
        transcript: r#"> any 1 m + 1 s
error: illegal operation: m + s
  ┌─ <in>:1:1
  │
1 │ 1 m + 1 s
  │ ^^^^^^^^^ illegal operation: m + s

> any '2^0.5'
error: the power of a number must be an integer
  ┌─ <in>:1:1
  │
1 │ 2^0.5
  │ ^^^^^ the power of a number must be an integer"#,
        chapter: (
            "calculating#when-something-is-wrong",
            "When something is wrong",
        ),
    },
];

/// The same sums, with floating point numbers and with anything.
const FLOAT: &str = r#"> python3 -c 'print(0.1 + 0.2)'
0.30000000000000004

> python3 -c 'print(0.1 * 3 == 0.3)'
False"#;
const EXACT: &str = r#"> any 0.1 + 0.2
0.3

> any 0.1 * 3
0.3"#;

/// Kinds of units, and some of each.
const UNITS: &[(&str, &str)] = &[
    ("Length", "m, in, ft, yd, mi, nmi, furlong, au"),
    ("Mass", "g, oz, lb, stone, ton, Da"),
    ("Volume", "l, cc, tsp, tbsp, cup, pint, gal"),
    ("Time", "s, min, h, day, week, month, year"),
    ("Energy and power", "J, eV, btu, W"),
    ("Temperature", "K, °C, °F"),
    ("Electricity", "A, C, V, Ω, F, S, H, T, Wb"),
    ("Information", "B"),
];

const PROMISES: &[(&str, &str)] = &[
    (
        "It never goes online",
        "Every fact is built into the program, so answers come at once, and wherever you are.",
    ),
    (
        "Exact until it says otherwise",
        "Numbers are fractions that grow as large as they need to. When an answer is cut short, a … says so.",
    ),
    (
        "Units are checked",
        "Multiply and divide, and the units follow along. Add meters to seconds, and you are told that it makes no sense.",
    ),
    (
        "It tells you what it used",
        "Facts are found from a few words. Ask it to describe an answer, and it names each fact that went into it, and where that comes from.",
    ),
    (
        "It speaks your shell",
        "It exits with an error when a query does, so it fits in scripts, and it is a single program with nothing to set up.",
    ),
    (
        "It keeps itself up to date",
        "One command installs the latest release of any, which comes with the latest facts.",
    ),
];

#[derive(Properties, PartialEq)]
struct CommandProps {
    text: AttrValue,
}

/// A command to run, and a button that copies it.
#[function_component]
fn Command(props: &CommandProps) -> Html {
    let label = use_state(|| "Copy");

    let onclick = {
        let label = label.clone();
        let text = props.text.clone();

        Callback::from(move |_: MouseEvent| {
            let Some(window) = web_sys::window() else {
                return;
            };

            let promise = window.navigator().clipboard().write_text(&text);
            let label = label.clone();

            spawn_local(async move {
                match JsFuture::from(promise).await {
                    Ok(_) => label.set("Copied"),
                    Err(_) => label.set("Press Ctrl+C"),
                }
            });
        })
    };

    html! {
        <div class={class::COMMAND}>
            <code class={class::COMMAND_TEXT}>{ props.text.clone() }</code>
            <button type="button" class={class::COMMAND_COPY} {onclick} aria-live="polite">
                { *label }
            </button>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct TerminalProps {
    text: &'static str,
}

/// A session: commands are marked, answers stand out and errors are red.
#[function_component]
fn Terminal(props: &TerminalProps) -> Html {
    let line = |line: &'static str| {
        if let Some(rest) = line.strip_prefix(">") {
            return html! { <><span class={class::PROMPT}>{ ">" }</span><b>{ rest }</b>{ "\n" }</> };
        }

        if let Some(rest) = line.strip_prefix("error:") {
            return html! { <><span class={class::ERROR}>{ "error:" }</span>{ rest }{ "\n" }</> };
        }

        let tone = if line.starts_with('#') || line.starts_with('"') {
            class::INFO
        } else if line.starts_with(' ') || line.contains(" │") {
            class::MUTED
        } else {
            class::ANSWER
        };

        html! { <><span class={tone}>{ line }</span>{ "\n" }</> }
    };

    html! {
        <pre class={class::TERMINAL} tabindex="0">{ for props.text.lines().map(line) }</pre>
    }
}

#[function_component]
fn Demos() -> Html {
    let selected = use_state(|| AttrValue::from(DEMOS[0].tab));

    let demo = DEMOS
        .iter()
        .find(|demo| demo.tab == selected.as_str())
        .unwrap_or(&DEMOS[0]);

    let on_change = {
        let selected = selected.clone();
        Callback::from(move |value| selected.set(value))
    };

    let tabs = DEMOS
        .iter()
        .map(|demo| TabItem::new(demo.tab, demo.tab))
        .collect::<Vec<_>>();

    html! {
        <div class={class::DEMO}>
            <Tabs {tabs} value={(*selected).clone()} {on_change} label="What anything does"
                class={class::DEMO_TABS} />
            <div class={class::DEMO_BODY}>
                <div class={class::DEMO_ABOUT}>
                    <h3>{ demo.title }</h3>
                    <p>{ demo.about }</p>
                    <a href={format!("#/manual/{}", demo.chapter.0)}>{ demo.chapter.1 }</a>
                </div>
                <Terminal text={demo.transcript} />
            </div>
        </div>
    }
}

#[function_component]
pub fn Home() -> Html {
    html! {
        <main>
            <section class={class::HERO}>
                <div class={class::HERO_INNER}>
                    <div class={class::PITCH}>
                        <h1>{ "Ask your terminal " }<span>{ "anything" }</span></h1>
                        <p>
                            { "A calculator that knows its units and its facts. Ask how many cups \
                               go in a gallon, or what share of the world lives in Finland, and " }
                            <code>{ "any" }</code>
                            { " answers with perfect precision, right where you are." }
                        </p>
                        <Command text={INSTALL} />
                        <Cluster>
                            <Button variant={ButtonVariant::Primary} href="#tour">{ "See what it does" }</Button>
                            <Button variant={ButtonVariant::Ghost} href="#/manual/">{ "Read the manual" }</Button>
                        </Cluster>
                        <small>{ "For Linux, macOS and Windows. Free and open source." }</small>
                    </div>
                    <div class={class::ART}>
                        { Html::from_html_unchecked(AttrValue::Static(HERO)) }
                    </div>
                </div>
            </section>

            <section class={class::SECTION} id="tour">
                <h2>{ "Questions in, answers out" }</h2>
                <Demos />
            </section>

            <section class={class::SECTION}>
                <h2>{ "Not almost. Exactly." }</h2>
                <div class={class::COMPARE}>
                    <div>
                        <h3>{ "With floating point numbers" }</h3>
                        <Terminal text={FLOAT} />
                        <p>
                            { "Most calculators and programming languages keep numbers in binary, \
                               where a tenth can't be written down exactly. The error is small, \
                               until it isn't." }
                        </p>
                    </div>
                    <div>
                        <h3>{ "With anything" }</h3>
                        <Terminal text={EXACT} />
                        <p>
                            { "anything keeps every number as a fraction, so a tenth is a tenth. \
                               Only the facts that were measured and a few functions are not exact, \
                               and the manual says which." }
                        </p>
                        <a href="#/manual/calculating#perfect-precision">{ "Perfect precision" }</a>
                    </div>
                </div>
            </section>

            <section class={class::SECTION}>
                <h2>{ "Units, all of them in their place" }</h2>
                <div class={class::UNITS}>
                    <div>
                        <p>
                            { "Every unit of the SI system, the imperial and US units you run \
                               into in recipes and on road signs, and a few for the stars. All of \
                               them take a prefix, from yocto to yotta." }
                        </p>
                        <p>
                            { "Multiply a power by a time and you get an energy, and " }<code>{ "to" }</code>
                            { " turns it into the unit that you want." }
                        </p>
                        <a href="#/manual/unit-list">{ "List of units" }</a>
                    </div>
                    <dl class={class::UNIT_KINDS}>
                        { for UNITS.iter().map(|(kind, units)| html! {
                            <div><dt>{ *kind }</dt><dd><code>{ *units }</code></dd></div>
                        }) }
                    </dl>
                </div>
            </section>

            <section class={class::SECTION}>
                <h2>{ "Small, and good at its job" }</h2>
                <div class={class::PROMISES}>
                    { for PROMISES.iter().map(|(title, text)| html! {
                        <div><h3>{ *title }</h3><p>{ *text }</p></div>
                    }) }
                </div>
            </section>

            <section class={class::INSTALL} id="install">
                <div class={class::INSTALL_INNER}>
                    <div>
                        <h2>{ "Get it" }</h2>
                        <p>
                            { "There are prebuilt binaries for x86_64 Linux, Macs with Apple silicon \
                               and x86_64 Windows. The script puts " }<code>{ "any" }</code>
                            { " in " }<code>{ "~/.local/bin" }</code>{ "." }
                        </p>
                        <p>
                            { "On Windows, or if you prefer an .rpm or a .deb, download it from the " }
                            <a href={format!("{GITHUB}/releases")}>{ "releases" }</a>
                            { ". For everything else, see " }
                            <a href="#/manual/installing">{ "Installing anything" }</a>{ "." }
                        </p>
                    </div>
                    <Stack gap={Gap::Loose}>
                        <div>
                            <h3>{ "With the install script" }</h3>
                            <Command text={INSTALL} />
                        </div>
                        <div>
                            <h3>{ "With Cargo" }</h3>
                            <Command text={CARGO} />
                        </div>
                        <div>
                            <h3>{ "Then ask it something" }</h3>
                            <Command text="any 1 mile to km" />
                        </div>
                    </Stack>
                </div>
            </section>
        </main>
    }
}
