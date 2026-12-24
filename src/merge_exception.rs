//! `PHPCR\MergeException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/MergeException.php

use crate::exception::ExceptionClass;

/// Exception thrown by `NodeInterface::merge()`.
#[derive(Debug)]
pub struct MergeException;

impl ExceptionClass for MergeException {
    const CLASS: &str = "PHPCR\\MergeException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
