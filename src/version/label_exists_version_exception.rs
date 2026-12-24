//! `PHPCR\Version\LabelExistsVersionException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Version/LabelExistsVersionException.php

use crate::exception::ExceptionClass;

/// Exception thrown by `VersionHistoryInterface::addVersionLabel()` if
/// `moveLabel` is set to false and an attempt is made to add a label that
/// already exists in the `VersionHistory`.
#[derive(Debug)]
pub struct LabelExistsVersionException;

impl ExceptionClass for LabelExistsVersionException {
    const CLASS: &str = "PHPCR\\Version\\LabelExistsVersionException";
    const PARENT: &str = "PHPCR\\Version\\VersionException";
}
