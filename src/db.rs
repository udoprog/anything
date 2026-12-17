use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;

use because::Context as _;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::{
    Field, IndexRecordOption, Schema, TextFieldIndexing, TextOptions, Value, STORED,
};
use tantivy::tokenizer::{AsciiFoldingFilter, LowerCaser, NgramTokenizer, TextAnalyzer};
use tantivy::{Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument};

use crate::compound::Compound;
use crate::rational::Rational;

mod error;
pub use self::error::Error;
pub(crate) use self::error::Message;

const SOURCES_BIN_GZ: &str = "sources.bin.gz";

/// A match from the database.
pub(crate) enum Match {
    /// A constant was matched.
    Constant(Constant),
}

/// A single constant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constant {
    /// The identifier of a source.
    #[serde(default)]
    pub source: Option<u64>,
    /// Tokens that can be queried for.
    #[serde(default)]
    pub tokens: Vec<Box<str>>,
    /// The description of a constant.
    pub description: Box<str>,
    /// The value of a constant.
    pub value: Rational,
    /// The unit of a constant.
    pub unit: Compound,
}

/// A single source.
#[derive(Debug, Serialize, Deserialize)]
pub struct Source {
    /// The unique identifier of a source.
    pub id: u64,
    /// The description of a source.
    pub description: Box<str>,
    /// The URL that a source came from.
    pub url: Option<Box<str>>,
}

#[derive(Debug, Default)]
struct Sources {
    /// Vector of sources.
    sources: Vec<Source>,
    /// Map of identifiers to source index.
    map: HashMap<u64, usize>,
}

impl<'de> Deserialize<'de> for Sources {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawSources {
            /// Vector of sources.
            sources: Vec<Source>,
        }

        let sources = RawSources::deserialize(deserializer)?;

        let mut map = HashMap::new();

        for (index, source) in sources.sources.iter().enumerate() {
            map.insert(source.id, index);
        }

        Ok(Self {
            sources: sources.sources,
            map,
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct Doc {
    #[serde(default)]
    pub constants: Vec<PartialConstant>,
    #[serde(default)]
    #[allow(unused)]
    pub sources: Vec<Source>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PartialConstant {
    pub tokens: Vec<Box<str>>,
    #[serde(flatten)]
    pub content: serde_cbor::Value,
}

/// The database of facts.
pub struct Db {
    sources: Sources,
    index: Index,
    reader: IndexReader,
    field_data: Field,
    field_name: Field,
}

impl Db {
    /// Get information on the given source by Id.
    pub fn get_source(&self, id: u64) -> Option<&Source> {
        let index = self.sources.map.get(&id).copied()?;
        self.sources.sources.get(index)
    }

    /// Only open the database in-memory.
    pub fn in_memory() -> Result<Self, Error> {
        Self::open_inner(true)
    }

    /// Open the default database.
    pub fn open() -> Result<Self, Error> {
        Self::open_inner(false)
    }

    fn open_inner(in_memory: bool) -> Result<Self, Error> {
        let mut config = crate::config::open()?;

        let hash = config.hash_assets();

        let mut rebuild = match config.meta.database_hash.as_deref() {
            Some(existing) if !in_memory => existing != hash,
            _ => true,
        };

        let index = if in_memory {
            let schema = build_schema();
            Index::create_in_ram(schema)
        } else {
            let (index_rebuild, index) = open_index(&config)?;
            rebuild = rebuild || index_rebuild;
            index
        };

        let ngram = NgramTokenizer::new(1, 7, true).context(Message::OpeningIndex)?;

        // Accents are folded, so that `cote` finds Côte d'Ivoire.
        let tokenizer = TextAnalyzer::builder(ngram)
            .filter(LowerCaser)
            .filter(AsciiFoldingFilter)
            .build();

        index.tokenizers().register("ngram", tokenizer);

        let schema = index.schema();

        let field_data = schema.get_field("data").context(Message::OpeningIndex)?;

        let field_name = schema.get_field("name").context(Message::OpeningIndex)?;

        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()
            .context(Message::OpeningIndex)?;

        let sources = match config.get_asset(SOURCES_BIN_GZ) {
            Some(bytes) => load_bytes(bytes.data.as_ref()).context(Message::ReadingSources)?,
            None => Default::default(),
        };

        let mut db = Self {
            sources,
            index,
            reader,
            field_data,
            field_name,
        };

        if rebuild {
            log::info!("rebuilding search index at {}", config.index_path.display());

            let mut writer = db
                .index
                .writer(50_000_000)
                .context(Message::RebuildingIndex)?;

            writer
                .delete_all_documents()
                .context(Message::RebuildingIndex)?;

            for name in config.assets() {
                if name == SOURCES_BIN_GZ {
                    continue;
                }

                if let Some(content) = config.get_asset(name.as_ref()) {
                    db.load_bytes(&mut writer, name.as_ref(), content.data.as_ref())?;
                }
            }

            writer.commit().context(Message::RebuildingIndex)?;
            db.reader.reload().context(Message::RebuildingIndex)?;

            config.meta.version = Some(config.this_version.to_owned());
            config.meta.database_hash = Some(hash);

            if !in_memory {
                config.write_meta()?;
            }
        }

        Ok(db)
    }

    /// Perform a lookup over the given string.
    ///
    /// Constants which have every word of it as a token rank above those which
    /// only match by prefix, regardless of score.
    pub(crate) fn lookup(&self, text: &str) -> Result<Option<Match>, Error> {
        // Only the words are searched for, so that what is between them isn't
        // read as the syntax of a query: the `-` in `guinea-bissau` would
        // exclude `bissau`, and the `'` in `d'ivoire` is an error.
        let text = words(text);
        let text = text.as_str();

        if text.is_empty() {
            return Ok(None);
        }

        let searcher = self.reader.searcher();

        let query_parser = QueryParser::for_index(&self.index, vec![self.field_name]);
        let query = query_parser.parse_query(text).context(Message::BadQuery)?;

        // Every document is collected: an exact match can score arbitrarily low,
        // and which of several equally scored ones comes first depends on how
        // they were split into segments.
        let limit = searcher.num_docs() as usize;

        let top_docs = searcher
            .search(&query, &TopDocs::with_limit(limit.max(1)).order_by_score())
            .context(Message::Search)?;

        let words = text.split_whitespace().count();
        // Whether it is an exact match, its score, and the constant.
        let mut best: Option<(bool, f32, Constant)> = None;

        for (score, id) in top_docs {
            // An exact match can only be replaced by one which scores the same.
            if matches!(&best, Some((true, top, _)) if score < *top) {
                break;
            }

            let doc: TantivyDocument = searcher.doc(id).context(Message::Search)?;

            let Some(bytes) = doc
                .get_first(self.field_data)
                .and_then(|value| value.as_bytes())
            else {
                continue;
            };

            // A lower scoring constant can only win by being an exact match,
            // which is cheaper to check than decoding all of it.
            if matches!(&best, Some((_, top, _)) if score < *top) {
                let Ok(Tokens { tokens }) = serde_cbor::from_slice(bytes) else {
                    continue;
                };

                if exact_words(text, &tokens) != words {
                    continue;
                }
            }

            let c: Constant = match serde_cbor::from_slice(bytes) {
                Ok(c) => c,
                Err(..) => continue,
            };

            let exact = exact_words(text, &c.tokens) == words;

            let better = match &best {
                Some((best_exact, top, b)) if *best_exact == exact => {
                    score >= *top && tie_key(text, &c) < tie_key(text, b)
                }
                Some(..) => exact,
                None => true,
            };

            if better {
                best = Some((exact, score, c));
            }
        }

        Ok(best.map(|(_, _, c)| Match::Constant(c)))
    }

    /// Load a document from the given bytes.
    pub(crate) fn load_bytes(
        &mut self,
        writer: &mut IndexWriter,
        name: &str,
        bytes: &[u8],
    ) -> Result<(), Error> {
        let loading = || Message::Loading(name.into());
        let doc: Doc = load_bytes(bytes).with_context(loading)?;

        for c in doc.constants {
            let mut doc = TantivyDocument::default();

            let bytes = serde_cbor::to_vec(&c).with_context(loading)?;
            doc.add_bytes(self.field_data, &bytes);

            for token in &c.tokens {
                doc.add_text(self.field_name, token.as_ref());
            }

            writer.add_document(doc).with_context(loading)?;
        }

        Ok(())
    }
}

/// The tokens of a serialized [`Constant`].
#[derive(Deserialize)]
struct Tokens<'a> {
    #[serde(borrow)]
    tokens: Vec<&'a str>,
}

/// The words of `text`, in lowercase and separated by single spaces.
///
/// A word is made of letters and digits, and everything else separates them.
fn words(text: &str) -> String {
    let mut out = String::new();

    for word in text.split(|c: char| !c.is_alphanumeric()) {
        if word.is_empty() {
            continue;
        }

        if !out.is_empty() {
            out.push(' ');
        }

        out.extend(word.chars().flat_map(char::to_lowercase));
    }

    out
}

/// Number of words in the query which are among the tokens, ignoring case.
fn exact_words(query: &str, tokens: &[impl AsRef<str>]) -> usize {
    query
        .split_whitespace()
        .filter(|word| tokens.iter().any(|t| t.as_ref().eq_ignore_ascii_case(word)))
        .count()
}

/// Order between equally scored constants, where the smallest wins: most words
/// of the query that are tokens of the constant, then description.
fn tie_key<'a>(query: &str, c: &'a Constant) -> (Reverse<usize>, &'a str) {
    (Reverse(exact_words(query, &c.tokens)), &c.description)
}

fn open_index(config: &crate::config::Config) -> Result<(bool, Index), Error> {
    let force_rebuild = match config.meta.version.as_deref() {
        Some(version) => version != config.this_version,
        _ => true,
    };

    if !force_rebuild {
        if let Ok(index) = Index::open_in_dir(&config.index_path) {
            log::trace!("opened index: {}", config.index_path.display());
            return Ok((false, index));
        }
    }

    let creating = || Message::CreatingIndex(config.index_path.clone());

    if config.index_path.is_dir() {
        log::info!("removing index: {}", config.index_path.display());
        fs::remove_dir_all(&config.index_path).with_context(creating)?;
    }

    fs::create_dir_all(&config.index_path).with_context(creating)?;
    let schema = build_schema();
    let index = Index::create_in_dir(&config.index_path, schema).with_context(creating)?;
    Ok((true, index))
}

fn build_schema() -> Schema {
    let text_field_indexing = TextFieldIndexing::default()
        .set_tokenizer("ngram")
        .set_index_option(IndexRecordOption::WithFreqsAndPositions);
    let text_options = TextOptions::default()
        .set_indexing_options(text_field_indexing)
        .set_stored();

    let mut schema = Schema::builder();
    schema.add_bytes_field("data", STORED);

    schema.add_text_field("name", text_options);
    schema.build()
}

fn load_bytes<T>(bytes: &[u8]) -> Result<T, serde_cbor::Error>
where
    for<'de> T: Deserialize<'de>,
{
    let bytes = GzDecoder::new(Cursor::new(bytes));
    serde_cbor::from_reader(bytes)
}

#[cfg(test)]
mod tests {
    use super::{tie_key, words, Constant};
    use crate::compound::Compound;
    use crate::rational::Rational;

    fn constant(token: &str, description: &str) -> Constant {
        Constant {
            source: None,
            tokens: vec![token.into()],
            description: description.into(),
            value: Rational::integer(1u32),
            unit: Compound::empty(),
        }
    }

    #[test]
    fn words_of_a_query() {
        assert_eq!(
            words("population Guinea-Bissau"),
            "population guinea bissau"
        );
        assert_eq!(words("Côte d'Ivoire"), "côte d ivoire");
        assert_eq!(words(" (a)  OR b* "), "a or b");
        assert_eq!(words("-"), "");
    }

    #[test]
    fn exact_token_wins_a_tie() {
        let exact = constant("io", "Z");
        let prefix = constant("iocaste", "A");
        assert!(tie_key("IO", &exact) < tie_key("IO", &prefix));
        assert!(tie_key("i", &prefix) < tie_key("i", &exact));
    }
}
