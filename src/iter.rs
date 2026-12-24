//! The iterators that the interfaces give (`\Iterator`).
//!
//! An implementation can load an entry when it is read, so each entry is a
//! `Result`: PHP throws from `current()` or `next()`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;

/// `\Iterator<T>`: values without keys.
pub type Iter<T> = Box<dyn Iterator<Item = Result<T, Thrown>> + Send>;

/// `\Iterator<string, T>`: names (or paths) and values.
pub type NamedIter<T> = Iter<(String, T)>;

/// `new \ArrayIterator($values)`.
pub fn items<T: Send + 'static>(values: Vec<T>) -> Iter<T> {
    Box::new(values.into_iter().map(Ok))
}

/// `new \ArrayIterator($values)` with string keys.
pub fn named_items<T: Send + 'static>(values: Vec<(String, T)>) -> NamedIter<T> {
    items(values)
}
