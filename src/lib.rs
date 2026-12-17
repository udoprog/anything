//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/anything-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/anything)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/anything.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/anything)
//! [<img alt="site" src="https://img.shields.io/badge/site-anything-e78ac3?style=for-the-badge" height="20">](https://udoprog.github.io/anything/)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-anything-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/anything)
//!
//! <img alt="A sheet of graph paper with a ruler, a thermometer, the Earth and its Moon, and cards with questions and their answers" src="https://raw.githubusercontent.com/udoprog/anything/main/site/art/hero.svg" width="480">
//!
//! **Ask your terminal anything.**
//!
//! anything is a calculator for your terminal that knows about units and facts.
//! Type a question the way that you would say it, and `any` answers it with
//! perfect precision, without having to go online:
//!
//! ```text
//! > any 3dl to m^3
//! 0.0003 m³
//!
//! > any 100 km/h to m/s
//! 27.777777777777… m/s
//!
//! > any earth mass / moon mass
//! 81.271052924644…
//!
//! > any population finland / population world
//! 0.000692213478206…
//!
//! > any 0.1 + 0.2
//! 0.3
//! ```
//!
//! **[Visit the site][site]** for a tour, or **[read the manual][manual]** for how
//! all of it works.
//!
//! <br>
//!
//! ## Try it
//!
//! On Linux or macOS:
//!
//! ```sh
//! curl -fsSL https://udoprog.github.io/anything/install.sh | sh
//! ```
//!
//! Or with Cargo:
//!
//! ```sh
//! cargo install --locked anything
//! ```
//!
//! On Windows, download the zip from the latest [release][releases]. Then ask it
//! something:
//!
//! ```sh
//! any 1 mile to km
//! ```
//!
//! From then on, `any --self-update` updates it to the latest release, which comes
//! with the latest facts. There are also `.rpm` and `.deb` packages, see
//! [Installing anything][installing].
//!
//! <br>
//!
//! ## What it does
//!
//! * **It is exact.** Numbers are fractions of integers that grow as large as they
//!   need to, so `0.1 + 0.2` is `0.3`, and nothing is rounded along the way. When
//!   an answer has more digits than fit, a `…` says so, and `--exact` shows the
//!   fraction.
//! * **It knows its units.** The SI units and their prefixes, the imperial and US
//!   units, and a few for the stars. Multiply and divide them, and the units
//!   follow along. `to` converts to the unit that you want, and adding meters to
//!   seconds is an error, not a number.
//! * **It knows facts.** The population of every country from 1950 to 2023, the
//!   planets and their moons, and physical constants are built in. Ask for one in
//!   a few words, like `population sweden` or `mars radius`, and calculate with it.
//! * **It shows its work.** `--describe` names every fact that went into an answer,
//!   and where it comes from. When a query doesn't make sense, `any` points out
//!   where.
//! * **It is a small program.** One binary with everything built in, that never
//!   goes online for an answer, and exits with an error when a query does, so it
//!   fits in scripts.
//!
//! You can think of it as a much smaller Wolfram Alpha that lives in your terminal.
//!
//! <br>
//!
//! ## Using it from Rust
//!
//! anything is also a library, which puts its calculator in your own program. Add
//! it without its default features, which are only for the `any` program:
//!
//! ```toml
//! [dependencies]
//! anything = { version = "0.2.0", default-features = false }
//! ```
//!
//! ```rust
//! use anything::rational::DisplaySpec;
//! use anything::{parse, query, Db, Options};
//!
//! let db = Db::in_memory()?;
//! let parsed = parse("3dl to m^3")?;
//!
//! let mut descriptions = Vec::new();
//! let mut values = query(&parsed, &db, Options::default(), &mut descriptions);
//!
//! let value = values.next().ok_or("no answer")??;
//! let spec = DisplaySpec::default();
//! assert_eq!(value.value.display(&spec).to_string(), "0.0003");
//! assert_eq!(value.unit.to_string(), "m³");
//! # Ok::<_, Box<dyn std::error::Error>>(())
//! ```
//!
//! See [Using it from Rust][library] in the manual for more.
//!
//! [installing]: https://udoprog.github.io/anything/#/manual/installing
//! [library]: https://udoprog.github.io/anything/#/manual/library
//! [manual]: https://udoprog.github.io/anything/#/manual/
//! [releases]: https://github.com/udoprog/anything/releases
//! [site]: https://udoprog.github.io/anything/

#![deny(missing_docs)]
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

mod compound;
mod config;
mod db;
mod error;
mod eval;
mod generated;
mod numeric;
mod powers;
mod prefix;
mod query;
pub mod rational;
#[doc(hidden)]
pub mod syntax;
mod unit;
mod unit_parser;
pub mod units;

pub use self::compound::{Compound, UpdateError};
pub use self::db::{Constant, Db, Error as DbError, Source};
pub use self::error::Error;
pub use self::numeric::Numeric;
pub use self::powers::Powers;
pub use self::query::{parse, query, Description, Options, Query};
pub use self::rational::Rational;
pub use self::unit::Unit;
