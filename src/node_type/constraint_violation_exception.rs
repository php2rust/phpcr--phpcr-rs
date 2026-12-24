//! `PHPCR\NodeType\ConstraintViolationException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/ConstraintViolationException.php

use crate::exception::ExceptionClass;

/// Exception thrown when an action would violate a constraint on repository
/// structure.
///
/// For example, when an attempt is made to persistently add an item to a node
/// that would violate that node's node type.
#[derive(Debug)]
pub struct ConstraintViolationException;

impl ExceptionClass for ConstraintViolationException {
    const CLASS: &str = "PHPCR\\NodeType\\ConstraintViolationException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
