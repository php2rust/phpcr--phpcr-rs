//! `PHPCR\InvalidLifecycleTransitionException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/InvalidLifecycleTransitionException.php

use crate::exception::ExceptionClass;

/// Exception thrown by Lifecycle management-related methods.
#[derive(Debug)]
pub struct InvalidLifecycleTransitionException;

impl ExceptionClass for InvalidLifecycleTransitionException {
    const CLASS: &str = "PHPCR\\InvalidLifecycleTransitionException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
