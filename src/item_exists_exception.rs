//! `PHPCR\ItemExistsException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/ItemExistsException.php

use crate::exception::ExceptionClass;

/// An exception thrown when an attempt is made to place an item in a position
/// where another item already exists.
#[derive(Debug)]
pub struct ItemExistsException;

impl ExceptionClass for ItemExistsException {
    const CLASS: &str = "PHPCR\\ItemExistsException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
