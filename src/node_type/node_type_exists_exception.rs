//! `PHPCR\NodeType\NodeTypeExistsException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NodeTypeExistsException.php

use crate::exception::ExceptionClass;

/// Exception thrown when an attempt is made to register a node type that
/// already exists, and `allowUpdate` has not been set to true.
#[derive(Debug)]
pub struct NodeTypeExistsException;

impl ExceptionClass for NodeTypeExistsException {
    const CLASS: &str = "PHPCR\\NodeType\\NodeTypeExistsException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
