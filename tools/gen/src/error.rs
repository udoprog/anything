use std::io;
use std::path::PathBuf;

pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("Missing `CARGO_MANIFEST_DIR`")]
    MissingManifestDir,
    #[message("reading {path}")]
    Reading { path: PathBuf },
    #[message("parsing {path}")]
    Parsing { path: PathBuf },
    #[message("creating {path}")]
    Creating { path: PathBuf },
    #[message("writing {path}")]
    Writing { path: PathBuf },
    #[message("tried to register `{variant}` which has a conflicting id with `{other}`")]
    ConflictingId { variant: String, other: String },
}

#[derive(Debug, because::Source)]
enum Source {
    Io(io::Error),
    Toml(toml::de::Error),
    Format(genco::fmt::Error),
}
