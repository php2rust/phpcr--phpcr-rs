//! `PHPCR\Security\AccessControlException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/AccessControlException.php

use crate::exception::ExceptionClass;

/// Exception thrown by access control related methods of
/// `AccessControlManager`.
#[derive(Debug)]
pub struct AccessControlException;

impl ExceptionClass for AccessControlException {
    const CLASS: &str = "PHPCR\\Security\\AccessControlException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
