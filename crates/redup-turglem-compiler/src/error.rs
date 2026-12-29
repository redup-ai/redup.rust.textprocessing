//! Errors produced while parsing dictionary XML and building binary files.

use std::fmt;
use std::path::PathBuf;

/// Error from the dictionary compiler.
#[derive(Debug)]
pub enum CompileError {
    /// The XML is not well formed.
    Xml(roxmltree::Error),
    /// The XML structure does not match a dictionary file.
    XmlStructure {
        /// Description of the structure error.
        message: String,
    },
    /// A required attribute is missing.
    MissingAttribute {
        /// Element name.
        element: &'static str,
        /// Attribute name.
        attribute: &'static str,
    },
    /// A numeric attribute cannot be parsed.
    InvalidNumber {
        /// Element name.
        element: &'static str,
        /// Attribute name.
        attribute: &'static str,
        /// Raw attribute value.
        value: String,
    },
    /// A lemma references a paradigm index that does not exist.
    ParadigmOutOfRange {
        /// Lemma word.
        lemma: String,
        /// Referenced paradigm index.
        paradigm: u32,
        /// Number of paradigms in the file.
        count: usize,
    },
    /// A value does not fit the binary dictionary format.
    TooLarge {
        /// What does not fit.
        what: &'static str,
        /// The resulting size.
        value: usize,
    },
    /// A file could not be read or written.
    Io {
        /// Path of the file.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },
}

impl CompileError {
    /// Creates an I/O error with the given path.
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        CompileError::Io {
            path: path.into(),
            source,
        }
    }
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::Xml(err) => write!(f, "invalid XML: {err}"),
            CompileError::XmlStructure { message } => write!(f, "invalid XML structure: {message}"),
            CompileError::MissingAttribute { element, attribute } => {
                write!(f, "element <{element}> is missing attribute {attribute:?}")
            }
            CompileError::InvalidNumber {
                element,
                attribute,
                value,
            } => write!(
                f,
                "element <{element}> has invalid number {value:?} in attribute {attribute:?}"
            ),
            CompileError::ParadigmOutOfRange {
                lemma,
                paradigm,
                count,
            } => write!(
                f,
                "lemma {lemma:?} references paradigm {paradigm}, but there are only {count}"
            ),
            CompileError::TooLarge { what, value } => {
                write!(f, "{what} exceeds the dictionary format limit: {value}")
            }
            CompileError::Io { path, source } => {
                write!(f, "failed to access {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for CompileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CompileError::Xml(err) => Some(err),
            CompileError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<roxmltree::Error> for CompileError {
    fn from(err: roxmltree::Error) -> Self {
        CompileError::Xml(err)
    }
}
