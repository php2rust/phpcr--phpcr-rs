//! `PHPCR\ValueFormatException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/ValueFormatException.php

use crate::exception::ExceptionClass;

/// Exception thrown when an attempt is made to assign a value to a property
/// that has an invalid format, given the type of the property.
///
/// Also thrown if an attempt is made to read the value of a property using a
/// type-specific read method of a type into which it is not convertible.
#[derive(Debug)]
pub struct ValueFormatException;

impl ExceptionClass for ValueFormatException {
    const CLASS: &str = "PHPCR\\ValueFormatException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
