//! `PHPCR\Query\InvalidQueryException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/InvalidQueryException.php

use crate::exception::ExceptionClass;

/// Thrown by methods of Query.
#[derive(Debug)]
pub struct InvalidQueryException;

impl ExceptionClass for InvalidQueryException {
    const CLASS: &str = "PHPCR\\Query\\InvalidQueryException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
