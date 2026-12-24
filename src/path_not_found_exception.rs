//! `PHPCR\PathNotFoundException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/PathNotFoundException.php

use crate::exception::ExceptionClass;

/// Exception thrown when no Item exists at the specified path or when the
/// specified path implies intermediary Nodes that do not exist.
#[derive(Debug)]
pub struct PathNotFoundException;

impl ExceptionClass for PathNotFoundException {
    const CLASS: &str = "PHPCR\\PathNotFoundException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
