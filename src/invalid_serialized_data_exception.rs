//! `PHPCR\InvalidSerializedDataException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/InvalidSerializedDataException.php

use crate::exception::ExceptionClass;

/// Exception to be thrown by the deserialization methods of Session.
///
/// This exception shall be thrown by the deserialization methods of Session
/// if the serialized data being input has an invalid format.
#[derive(Debug)]
pub struct InvalidSerializedDataException;

impl ExceptionClass for InvalidSerializedDataException {
    const CLASS: &str = "PHPCR\\InvalidSerializedDataException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
