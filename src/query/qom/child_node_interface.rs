//! `PHPCR\Query\QOM\ChildNodeInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/ChildNodeInterface.php

use crate::query::qom::ConstraintInterface;

/// Tests whether the selector node is a child of a node reachable by absolute
/// path path.
///
/// A node-tuple satisfies the constraint only if
/// `$selectorNode->getParent()->isSame($session->getNode($path)`) would
/// return true, where `selectorNode` is the node for the specified selector.
pub trait ChildNodeInterface: ConstraintInterface {
    /// Gets the name of the selector against which to apply this constraint.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;

    /// Gets the absolute path.
    ///
    /// Returns the path.
    fn get_parent_path(&self) -> &str;
}
