//! The `$nameFilter` and `$typeFilter` arguments (`string|string[]`).
//!
//! Upstream: none

/// A filter for the names of nodes and properties, or for node types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    /// A pattern: names divided by `|`, each with `*` for any characters.
    Pattern(String),
    /// A list of names or patterns.
    Names(Vec<String>),
}

impl From<&str> for Filter {
    fn from(pattern: &str) -> Self {
        Self::Pattern(pattern.to_owned())
    }
}

impl From<String> for Filter {
    fn from(pattern: String) -> Self {
        Self::Pattern(pattern)
    }
}

impl From<Vec<String>> for Filter {
    fn from(names: Vec<String>) -> Self {
        Self::Names(names)
    }
}

impl From<&[&str]> for Filter {
    fn from(names: &[&str]) -> Self {
        Self::Names(names.iter().map(|&name| name.to_owned()).collect())
    }
}
