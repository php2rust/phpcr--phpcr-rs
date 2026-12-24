//! `PHPCR\Query\QOM\SelectorInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/SelectorInterface.php

use crate::query::qom::SourceInterface;

/// Selects a subset of the nodes in the repository based on node type.
///
/// A selector selects every node in the repository, subject to access control
/// constraints, that satisfies at least one of the following conditions:
///
/// - the node's primary node type is `nodeType`
/// - the node's primary node type is a subtype of `nodeType`
/// - the node has a mixin node type that is `nodeType`
/// - the node has a mixin node type that is a subtype of `nodeType`
pub trait SelectorInterface: SourceInterface {
    /// Gets the name of the required node type.
    ///
    /// Returns the node type name.
    fn get_node_type_name(&self) -> &str;

    /// Gets the selector name.
    ///
    /// A selector's name can be used elsewhere in the query to identify the
    /// selector.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;
}
