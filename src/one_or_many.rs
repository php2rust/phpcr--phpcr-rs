//! What the getters of a property give (`T|T[]`).
//!
//! Upstream: none

/// The value of a property: one, or a list for a multi-value property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OneOrMany<T> {
    /// The value of a single-value property.
    One(T),
    /// The values of a multi-value property.
    Many(Vec<T>),
}

impl<T> OneOrMany<T> {
    /// The single value, or `None` for a list.
    pub fn one(self) -> Option<T> {
        match self {
            Self::One(value) => Some(value),
            Self::Many(_) => None,
        }
    }

    /// The values as a list: `(array) $value`.
    pub fn into_vec(self) -> Vec<T> {
        match self {
            Self::One(value) => vec![value],
            Self::Many(values) => values,
        }
    }

    /// The same form with each value changed by `f`.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> OneOrMany<U> {
        match self {
            Self::One(value) => OneOrMany::One(f(value)),
            Self::Many(values) => OneOrMany::Many(values.into_iter().map(f).collect()),
        }
    }
}
