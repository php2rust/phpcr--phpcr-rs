//! `PHPCR\UnsupportedRepositoryOperationException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/UnsupportedRepositoryOperationException.php

use crate::exception::ExceptionClass;

/// Thrown by methods that are not supported by a particular implementation.
#[derive(Debug)]
pub struct UnsupportedRepositoryOperationException;

impl ExceptionClass for UnsupportedRepositoryOperationException {
    const CLASS: &str = "PHPCR\\UnsupportedRepositoryOperationException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
