use std::io;
use std::path::PathBuf;

use tantivy::query::QueryParserError;
use tantivy::TantivyError;

/// Error raised when opening or searching the database.
///
/// Format with `{:#}` to include the causes.
#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("project directories not supported")]
    NoProjectDirectories,
    #[message("writing metadata to {0}")]
    WritingMeta(PathBuf),
    #[message("creating index in {0}")]
    CreatingIndex(PathBuf),
    #[message("opening search index")]
    OpeningIndex,
    #[message("reading sources")]
    ReadingSources,
    #[message("rebuilding search index")]
    RebuildingIndex,
    #[message("loading: {0}")]
    Loading(Box<str>),
    #[message("search error")]
    Search,
    #[message("bad query")]
    BadQuery,
}

#[derive(Debug, because::Source)]
enum Source {
    Io(io::Error),
    Tantivy(TantivyError),
    QueryParser(QueryParserError),
    Cbor(serde_cbor::Error),
    Json(serde_json::Error),
}
