# Working on anything

anything lives at [github.com/udoprog/anything](https://github.com/udoprog/anything).
This chapter is for when you want to change it: update its facts, add facts and
units of your own, or make a release.

The commands below are run from the root of the repository.

## How the facts are built

The facts that `any` knows are kept in the `db` directory, as compressed files
that are built into the program. They are made by the `assets` tool in
`tools/assets`, from these sources:

* `populations.bin.gz`: the populations of the [World Population Prospects
  2024](https://population.un.org/wpp/) of the United Nations, from its Excel
  file of the population by single age.
* `astronomics.bin.gz`: the planets and their moons, from the JSON files of
  [nasa-data-scraper](https://github.com/devstronomy/nasa-data-scraper), which
  holds [NASA's planetary fact
  sheets](https://nssdc.gsfc.nasa.gov/planetary/factsheet/).
* `files.bin.gz`: facts written by hand, in the TOML files of
  `tools/assets/db`.
* `sources.bin.gz`: where the facts come from, as shown by `--describe`.

## Updating the facts

```sh
cargo run --release -p assets -- --refresh
```

This downloads every source again, and builds the files in `db` from them.
Without `--refresh`, the downloads in the `cache` directory are used, which is
what you want when you have changed how the facts are built rather than the
data. The files are built the same way every time, so `git status` shows
whether anything has changed.

When the United Nations publishes a new revision of the World Population
Prospects, which it does every two years, the address of its file is changed in
`tools/assets/src/populations.rs`.

## Adding facts

Facts that don't come from a source of their own are written in the TOML files
in `tools/assets/db`, such as `physics.toml`:

```toml
[[constants]]
tokens = ["standard", "gravity", "g0"]
description = "Standard gravity (g0) or the nominal gravitational acceleration at the surface of the Earth"
unit = "m/s^2"
value = "9.80665"
```

* `tokens` are the words that the fact is found by.
* `description` is what `--describe` says that it is.
* `unit` is its unit, written as in a query. Leave it out for a number without
  a unit.
* `value` is its value, as a string so that it is exact.

Then build the facts again, without `--refresh`:

```sh
cargo run --release -p assets
```

## Adding units

Every unit has a name, the ways that it can be written, and what it is in terms
of the base units. The ways to write it are in `tools/gen/data.toml`, from which
the parser for units is generated:

```toml
[[units]]
type = "derived"
id = "0xd3c90003"
variant = "Mile"
names = ["mi", "mile", "miles"]
name = "length::MILE"
```

`name` is the definition of the unit in `src/units`, which says what it is made
of, how it is shown and how it converts to the base units:

```rust
/// Mile `mi` (`8fur`) or (`1609.344m`).
pub static MILE: Derived = Derived {
    id: crate::generated::ids::MILE,
    vtable: &DerivedVtable {
        powers: |powers, p| powers.insert(Unit::Meter, p),
        format: |f, _| write!(f, "mi"),
        conversion: Some(Conversion::Factor(ConversionFraction {
            numer: 1609344,
            denom: 1000,
        })),
    },
};
```

The `id` of a new unit has to be one that no other unit has, since units are
stored by it in the facts. Generate the parser again after a change:

```sh
cargo run -p gen && cargo fmt
```

Add a test to `tests/entry` for the conversions of the new unit.

## Testing

```sh
cargo test -p anything -p assets --all-targets
cargo test -p anything --doc
cargo clippy --all-features --all-targets
```

## The site and this manual

The site at [udoprog.github.io/anything](https://udoprog.github.io/anything/) is
in `site`, and this manual is in `manual`. The site is built with
[trug](https://crates.io/crates/trug):

```sh
trug serve -c site/Trug.toml
```

It is published to GitHub Pages every time that `main` is pushed, along with the
`install.sh` script, which trug renders from the description of the releases in
`site/Trug.toml`.

## Making a release

Releases are built by the Release workflow when a version is tagged:

1. Change the `version` in `Cargo.toml`, and commit it.
2. Tag the commit with the version, such as `0.2.0`, and push the tag.

The workflow builds `any` for x86\_64 Linux, aarch64 macOS and x86\_64 Windows,
and publishes a GitHub release with archives named
`anything-<version>-<arch>-<os>.tar.gz` (`.zip` on Windows), which the install
script and `any --self-update` install from, along with an `.rpm` and a `.deb`. Publish the crate with `cargo publish`.
