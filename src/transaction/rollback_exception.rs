//! `PHPCR\Transaction\RollbackException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Transaction/RollbackException.php

use crate::exception::ExceptionClass;

/// `RollbackException` exception is thrown when the transaction has been
/// rolled back instead of committed.
#[derive(Debug)]
pub struct RollbackException;

impl ExceptionClass for RollbackException {
    const CLASS: &str = "PHPCR\\Transaction\\RollbackException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
