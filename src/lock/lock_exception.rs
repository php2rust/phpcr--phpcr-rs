//! `PHPCR\Lock\LockException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Lock/LockException.php

use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};

use crate::exception::ExceptionClass;

const FAILURE_NODE_PATH: &str = "failureNodePath";

/// Exception thrown by the lock-related methods.
#[derive(Debug)]
pub struct LockException;

impl ExceptionClass for LockException {
    const CLASS: &str = "PHPCR\\Lock\\LockException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}

impl LockException {
    /// `new LockException($message, $code, $failureNodePath)`.
    ///
    /// If a path is passed it must be an absolute path in normalized,
    /// standard form, that is, each path segment must be a JCR name in
    /// qualified form, the path must have no trailing slash, no self or
    /// parent segments and no `[1]` indexes.
    pub fn at_node(
        message: impl Into<PhpString>,
        code: i64,
        failure_node_path: Option<&str>,
    ) -> Thrown {
        let thrown = Thrown::new(Self::CLASS, message, code);
        match failure_node_path {
            Some(path) => thrown.with_property(FAILURE_NODE_PATH, Value::from(path)),
            None => thrown,
        }
    }

    /// Returns the absolute path of the node that caused the error or `None`
    /// if the implementation chooses not to, or cannot, return a path.
    pub fn get_failure_node_path(thrown: &Thrown) -> Option<String> {
        match thrown.property(FAILURE_NODE_PATH) {
            Some(Value::String(path)) => Some(path.to_string()),
            _ => None,
        }
    }
}
