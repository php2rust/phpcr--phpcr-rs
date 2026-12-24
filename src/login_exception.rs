//! `PHPCR\LoginException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/LoginException.php

use crate::exception::ExceptionClass;

/// Shall be thrown in case of invalid login credentials.
///
/// Exception thrown by `RepositoryInterface::login()` and
/// `SessionInterface::impersonate()` if the specified credentials are
/// invalid.
#[derive(Debug)]
pub struct LoginException;

impl ExceptionClass for LoginException {
    const CLASS: &str = "PHPCR\\LoginException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
