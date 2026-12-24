//! The list of definition templates of a node type template (PHP's
//! `\ArrayObject`): a shared object that the caller changes.
//!
//! Upstream: none

use std::sync::{Arc, Mutex, MutexGuard};

use crate::poison::IgnorePoison;

/// A shared list of definitions; a clone is the same list.
#[derive(Debug)]
pub struct Templates<T: ?Sized>(Arc<Mutex<Vec<Arc<T>>>>);

impl<T: ?Sized> Clone for Templates<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: ?Sized> Default for Templates<T> {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl<T: ?Sized> Templates<T> {
    /// `new \ArrayObject($definitions)`.
    pub fn new(definitions: Vec<Arc<T>>) -> Self {
        Self(Arc::new(Mutex::new(definitions)))
    }

    fn list(&self) -> MutexGuard<'_, Vec<Arc<T>>> {
        self.0.lock().ignore_poison()
    }

    /// `$templates[] = $definition`.
    pub fn push(&self, definition: Arc<T>) {
        self.list().push(definition);
    }

    /// `unset($templates[$index])`: gives the removed definition.
    pub fn remove(&self, index: usize) -> Option<Arc<T>> {
        let mut list = self.list();
        (index < list.len()).then(|| list.remove(index))
    }

    /// `getArrayCopy()`.
    pub fn to_vec(&self) -> Vec<Arc<T>> {
        self.list().clone()
    }

    /// `count($templates)`.
    pub fn len(&self) -> usize {
        self.list().len()
    }

    /// Whether the list has no definition.
    pub fn is_empty(&self) -> bool {
        self.list().is_empty()
    }
}
