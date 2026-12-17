use std::collections::HashSet;

const STOP_WORDS: &str = include_str!("analyzer/stop_words.txt");

pub struct Analyzer {
    /// known stop words.
    stop_words: HashSet<String>,
}

impl Analyzer {
    /// The words of `text` which are not stop words, in lowercase.
    ///
    /// A word is made of letters and digits, and everything else separates
    /// them, like lookups do.
    pub(crate) fn filter<'a>(&'a self, text: &'a str) -> impl Iterator<Item = Box<str>> + 'a {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .filter_map(move |word| {
                let word = word.to_lowercase();

                if self.stop_words.contains(&word) {
                    None
                } else {
                    Some(word.into())
                }
            })
    }
}

/// Construct a new analyzer.
impl Default for Analyzer {
    fn default() -> Self {
        let mut stop_words = HashSet::new();

        for word in STOP_WORDS.split('\n') {
            let word = word.trim();

            if !word.is_empty() {
                stop_words.insert(word.to_owned());
            }
        }

        Self { stop_words }
    }
}
