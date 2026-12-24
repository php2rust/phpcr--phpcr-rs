//! `PHPCR\NodeType\InvalidNodeTypeDefinitionException`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/InvalidNodeTypeDefinitionException.php

use crate::exception::ExceptionClass;

/// Exception thrown when an attempt is made to register an invalid node type
/// definition template.
#[derive(Debug)]
pub struct InvalidNodeTypeDefinitionException;

impl ExceptionClass for InvalidNodeTypeDefinitionException {
    const CLASS: &str = "PHPCR\\NodeType\\InvalidNodeTypeDefinitionException";
    const PARENT: &str = "PHPCR\\RepositoryException";
}
