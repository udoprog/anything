use anything::{Constant, Source};
use because::Context;
use serde::Serialize;
use std::io;
use std::path::Path;

use crate::error::{Message, Result};

/// Write to the given path.
pub fn to_path<T>(path: impl AsRef<Path>, value: &T) -> Result<()>
where
    T: Serialize,
{
    let path = path.as_ref();
    println!("Writing to: {}", path.display());
    let mut f =
        std::fs::File::create(path).with_context(|| Message::Creating { path: path.into() })?;
    to_writer(&mut f, value).with_context(|| Message::Writing { path: path.into() })
}

/// Write to the given writer.
pub fn to_writer<W, T>(out: &mut W, value: &T) -> Result<()>
where
    W: io::Write,
    T: Serialize,
{
    let mut out = flate2::write::GzEncoder::new(out, Default::default());
    serde_cbor::to_writer(&mut out, value).context(Message::Serializing)?;
    out.finish().context(Message::CompressingDatabase)?;
    Ok(())
}

#[derive(Default, Serialize)]
/// A database with constants.
pub struct Db {
    /// Constant in the database.
    pub constants: Vec<Constant>,
}

#[derive(Default, Serialize)]
/// Data sources.
pub struct Sources {
    /// Sources in the database.
    pub sources: Vec<Source>,
}
