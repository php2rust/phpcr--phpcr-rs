//! `PHPCR\AccessDeniedException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/AccessDeniedException.php

use crate::exception::ExceptionClass;

/// Exception to be thrown by access-related methods.
#[derive(Debug)]
pub struct AccessDeniedException;

impl ExceptionClass for AccessDeniedException {
    const CLASS: &str = "PHPCR\\AccessDeniedException";
    const PARENT: &str = "PHPCR\\Security\\AccessControlException";
}
