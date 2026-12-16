use std::io;
use std::path::PathBuf;

use anything::rational::ParseRationalError;

pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("missing `CARGO_MANIFEST_DIR`")]
    MissingManifestDir,
    #[message("creating {path}")]
    Creating { path: PathBuf },
    #[message("reading {path}")]
    Reading { path: PathBuf },
    #[message("writing {path}")]
    Writing { path: PathBuf },
    #[message("parsing {path}")]
    Parsing { path: PathBuf },
    #[message("downloading {url}")]
    Downloading { url: String },
    #[message("compressing {name}")]
    Compressing { name: String },
    #[message("serializing the database")]
    Serializing,
    #[message("compressing the database")]
    CompressingDatabase,
    #[message("parsing {name}")]
    Deserializing { name: &'static str },
    #[message("divide by zero")]
    DivideByZero,
    #[message("parsing number `{number}`")]
    ParsingNumber { number: &'static str },
    #[message("parsing unit `{unit}`")]
    ParsingUnit { unit: &'static str },
    #[message("opening the population workbook")]
    OpeningWorkbook,
    #[message("reading the sheet `{name}`")]
    ReadingSheet { name: &'static str },
    #[message("couldn't find header row")]
    MissingHeaderRow,
    #[message("couldn't find region column")]
    MissingRegionColumn,
    #[message("couldn't find year column")]
    MissingYearColumn,
    #[message("couldn't find first index")]
    MissingFirstIndex,
    #[message("couldn't find last index")]
    MissingLastIndex,
    #[message("first index must be less than last index")]
    IndexOrder,
    #[message("missing_region")]
    MissingRegion,
    #[message("region is not a string")]
    RegionNotString,
}

#[derive(Debug, because::Source)]
enum Source {
    Error(Error),
    Anything(anything::Error),
    Rational(ParseRationalError),
    Io(io::Error),
    Http(reqwest::Error),
    Json(serde_json::Error),
    Toml(toml::de::Error),
    Cbor(serde_cbor::Error),
    Xlsx(calamine::XlsxError),
}
