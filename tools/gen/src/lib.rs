pub mod error;
pub mod units;

use std::fs;
use std::path::{Path, PathBuf};

use because::Context;
use genco::fmt;
use genco::lang::rust;

use crate::error::{Error, Message, Result};

/// Generate the unit sources from `data.toml`.
pub fn generate() -> Result<()> {
    let root = match std::env::var_os("CARGO_MANIFEST_DIR") {
        Some(root) => root,
        None => return Err(Error::from(Message::MissingManifestDir)),
    };

    let units_path = PathBuf::from(root).join("data.toml");
    let units = fs::read_to_string(&units_path).with_context(|| Message::Reading {
        path: units_path.clone(),
    })?;
    let doc: units::Doc = toml::from_str(&units).with_context(|| Message::Parsing {
        path: units_path.clone(),
    })?;

    let g = Path::new("src").join("generated");

    write_rust_file(g.join("unit.rs"), units::parser(&doc))?;
    write_rust_file(g.join("ids.rs"), units::ids(&doc)?)?;
    Ok(())
}

/// Write a rust file to the given path.
fn write_rust_file(path: impl AsRef<Path>, tokens: rust::Tokens) -> Result<()> {
    let path = path.as_ref();
    let f = fs::File::create(path).with_context(|| Message::Creating { path: path.into() })?;
    let mut w = fmt::IoWriter::new(f);
    let fmt = fmt::Config::from_lang::<rust::Rust>().with_indentation(fmt::Indentation::Space(4));
    let config = rust::Config::default();

    tokens
        .format_file(&mut w.as_formatter(&fmt), &config)
        .with_context(|| Message::Writing { path: path.into() })?;
    Ok(())
}
