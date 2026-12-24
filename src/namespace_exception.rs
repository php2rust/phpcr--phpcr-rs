//! `PHPCR\NamespaceException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NamespaceException.php

use crate::exception::ExceptionClass;

/// Definition of an Exception to be thrown in case of a namespace issue
/// within a session.
///
/// Exception thrown by `SessionInterface::setNamespacePrefix()` if the
/// specified uri is not registered in the `NamespaceRegistry`.
#[derive(Debug)]
pub struct NamespaceException;

impl ExceptionClass for NamespaceException {
    const CLASS: &str = "PHPCR\\NamespaceException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
