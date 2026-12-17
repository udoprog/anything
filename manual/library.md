# Using it from Rust

anything is also a Rust library, [`anything`](https://docs.rs/anything) on
crates.io, which lets you put its calculator in your own program. Add it
without its default features, which are only for the `any` program:

```toml
[dependencies]
anything = { version = "0.1", default-features = false }
```

A query is parsed with [`parse`], and then run against a database of facts with
[`query`], which gives you each of the answers in it:

```rust
use anything::rational::DisplaySpec;
use anything::{parse, query, Db, Options};

let db = Db::open()?;
let parsed = parse("3dl to m^3")?;

let mut descriptions = Vec::new();
let spec = DisplaySpec::default();

for value in query(&parsed, &db, Options::default(), &mut descriptions) {
    let value = value?;
    println!("{} {}", value.value.display(&spec), value.unit);
}
```

Each answer is a [`Numeric`], which is an exact [`Rational`] number and its unit,
a [`Compound`].

## The database

[`Db::open`] keeps a search index of the facts in your data directory, such as
`~/.local/share/facts` on Linux, so that it only has to be built once. It is
rebuilt when the facts change. [`Db::in_memory`] builds it in memory instead,
which takes a moment each time, but doesn't write anything to disk.

## Describing what was used

To find out which facts a query used, as `any --describe` does, pass
[`Options::describe`]. Each fact that was used is then added to the
descriptions:

```rust
use anything::{parse, query, Db, Description, Options};

let db = Db::in_memory()?;
let parsed = parse("earth mass / moon mass")?;

let mut descriptions = Vec::new();
let options = Options::default().describe();

for value in query(&parsed, &db, options, &mut descriptions) {
    value?;
}

for Description::Constant(words, constant) in &descriptions {
    println!("{words}: {}", constant.description);
}
```

[`Compound`]: https://docs.rs/anything/latest/anything/struct.Compound.html
[`Db::in_memory`]: https://docs.rs/anything/latest/anything/struct.Db.html#method.in_memory
[`Db::open`]: https://docs.rs/anything/latest/anything/struct.Db.html#method.open
[`Numeric`]: https://docs.rs/anything/latest/anything/struct.Numeric.html
[`Options::describe`]: https://docs.rs/anything/latest/anything/struct.Options.html#method.describe
[`parse`]: https://docs.rs/anything/latest/anything/fn.parse.html
[`query`]: https://docs.rs/anything/latest/anything/fn.query.html
[`Rational`]: https://docs.rs/anything/latest/anything/struct.Rational.html
