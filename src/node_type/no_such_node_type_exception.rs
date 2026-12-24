//! `PHPCR\NodeType\NoSuchNodeTypeException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NoSuchNodeTypeException.php

use crate::exception::ExceptionClass;

/// Exception thrown by node type-related methods.
#[derive(Debug)]
pub struct NoSuchNodeTypeException;

impl ExceptionClass for NoSuchNodeTypeException {
    const CLASS: &str = "PHPCR\\NodeType\\NoSuchNodeTypeException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
