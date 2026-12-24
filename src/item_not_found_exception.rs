//! `PHPCR\ItemNotFoundException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/ItemNotFoundException.php

use crate::exception::ExceptionClass;

/// Exception thrown by methods of Item, Node and Workspace when an item is
/// not found.
#[derive(Debug)]
pub struct ItemNotFoundException;

impl ExceptionClass for ItemNotFoundException {
    const CLASS: &str = "PHPCR\\ItemNotFoundException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
