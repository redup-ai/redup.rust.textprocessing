//! Character replacements used by fuzzy lookup (`similar_items`).

/// A set of single-character replacements (DAWG `compile_replaces`).
#[derive(Debug, Clone, Default)]
pub struct CharReplaces {
    pairs: Vec<(char, char)>,
}

impl CharReplaces {
    /// Creates a replacement set; if the same source character is repeated,
    /// the last replacement wins.
    pub fn new(pairs: impl IntoIterator<Item = (char, char)>) -> Self {
        let mut out: Vec<(char, char)> = Vec::new();
        for (from, to) in pairs {
            if let Some(slot) = out.iter_mut().find(|(k, _)| *k == from) {
                slot.1 = to;
            } else {
                out.push((from, to));
            }
        }
        Self { pairs: out }
    }

    /// Creates an empty replacement set.
    pub fn empty() -> Self {
        Self { pairs: Vec::new() }
    }

    /// Replacement for `c`, if any.
    pub(crate) fn replacement(&self, c: char) -> Option<char> {
        self.pairs
            .iter()
            .find(|(from, _)| *from == c)
            .map(|(_, to)| *to)
    }
}
