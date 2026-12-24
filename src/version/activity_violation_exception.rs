//! `PHPCR\Version\ActivityViolationException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Version/ActivityViolationException.php

use crate::exception::ExceptionClass;

/// Exception will be thrown by `NodeInterface::checkout()` and
/// `NodeInterface::checkpoint()` if an activity A is present on the current
/// session and any of the following conditions is met:
///
/// - There already is a node in another workspace that has a checked-out node
///   for the version history of N whose `jcr:activity` references A.
/// - There is a version in the version history of N that is not a predecessor
///   of N but whose `jcr:activity` references A.
#[derive(Debug)]
pub struct ActivityViolationException;

impl ExceptionClass for ActivityViolationException {
    const CLASS: &str = "PHPCR\\Version\\ActivityViolationException";
    const PARENT: &str = "PHPCR\\Version\\VersionException";
}
