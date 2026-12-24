//! `PHPCR\ConfigurationException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/ConfigurationException.php

use crate::exception::ExceptionClass;

/// Exception to throw when the options passed to the factory are invalid.
#[derive(Debug)]
pub struct ConfigurationException;

impl ExceptionClass for ConfigurationException {
    const CLASS: &str = "PHPCR\\ConfigurationException";
    const PARENT: &str = "InvalidArgumentException";
}
