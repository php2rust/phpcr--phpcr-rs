//! `PHPCR\Query\QOM\SameNodeJoinConditionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/SameNodeJoinConditionInterface.php

use crate::query::qom::JoinConditionInterface;

/// Tests whether two nodes are "the same" according to
/// `\PHPCR\ItemInterface::isSame()`.
///
/// If selector2Path is omitted: Tests whether the selector1 node is the same
/// as the selector2 node. A node-tuple satisfies the constraint only if:
/// `$selector1Node->isSame($selector2Node)` would return true, where
/// `$selector1Node` is the node for selector1 and `$selector2Node` is the
/// node for selector2.
///
/// Otherwise, if selector2Path is specified: Tests whether the selector1 node
/// is the same as a node identified by relative path from the selector2 node.
/// A node-tuple satisfies the constraint only if:
/// `$selector1Node->isSame($selector2Node->getNode($selector2Path)`) would
/// return true, where `$selector1Node` is the node for selector1 and
/// `$selector2Node` is the node for selector2.
pub trait SameNodeJoinConditionInterface: JoinConditionInterface {
    /// Gets the name of the first selector.
    ///
    /// Returns the selector name.
    fn get_selector1_name(&self) -> &str;

    /// Gets the name of the second selector.
    ///
    /// Returns the selector name.
    fn get_selector2_name(&self) -> &str;

    /// Gets the path relative to the second selector.
    ///
    /// Returns the relative path, or null if no path specified.
    fn get_selector2_path(&self) -> Option<&str>;
}
