//! `PHPCR\ReferentialIntegrityException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/ReferentialIntegrityException.php

use crate::exception::ExceptionClass;

/// Exception thrown on referential integrity violation.
#[derive(Debug)]
pub struct ReferentialIntegrityException;

impl ExceptionClass for ReferentialIntegrityException {
    const CLASS: &str = "PHPCR\\ReferentialIntegrityException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
