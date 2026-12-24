//! `PHPCR\NoSuchWorkspaceException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NoSuchWorkspaceException.php

use crate::exception::ExceptionClass;

/// Exception thrown by `RepositoryInterface::login()` when a specific
/// workspace is not found.
#[derive(Debug)]
pub struct NoSuchWorkspaceException;

impl ExceptionClass for NoSuchWorkspaceException {
    const CLASS: &str = "PHPCR\\NoSuchWorkspaceException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
