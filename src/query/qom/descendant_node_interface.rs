//! `PHPCR\Query\QOM\DescendantNodeInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/DescendantNodeInterface.php

use crate::query::qom::ConstraintInterface;

/// Tests whether the selector node is a descendant of a node reachable by
/// absolute path path.
///
/// A node-tuple satisfies the constraint only if:
///
/// `$selectorNode->getAncestor($n)->isSame(session->getNode($path)`) &&
/// `$selectorNode->getDepth()` > `$n`
///
/// would return true for some non-negative integer n, where `selectorNode` is
/// the node for the specified selector.
pub trait DescendantNodeInterface: ConstraintInterface {
    /// Gets the name of the selector against which to apply this constraint.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;

    /// Gets the absolute path.
    ///
    /// Returns the path.
    fn get_ancestor_path(&self) -> &str;
}
