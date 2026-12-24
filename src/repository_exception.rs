//! `PHPCR\RepositoryException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/RepositoryException.php

use crate::exception::ExceptionClass;

/// Main exception thrown by classes in this package.
///
/// May contain an error message and/or another nested exception.
#[derive(Debug)]
pub struct RepositoryException;

impl ExceptionClass for RepositoryException {
    const CLASS: &str = "PHPCR\\RepositoryException";
    const PARENT: &str = "RuntimeException";
}
