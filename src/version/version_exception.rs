//! `PHPCR\Version\VersionException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Version/VersionException.php

use crate::exception::ExceptionClass;

/// Exception thrown by `VersionInterface::addSuccessor()` if an invalid
/// version graph operation is attempted.
#[derive(Debug)]
pub struct VersionException;

impl ExceptionClass for VersionException {
    const CLASS: &str = "PHPCR\\Version\\VersionException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
