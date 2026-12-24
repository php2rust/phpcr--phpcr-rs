//! `PHPCR\Query\QOM\DescendantNodeJoinConditionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/DescendantNodeJoinConditionInterface.php

use crate::query::qom::JoinConditionInterface;

/// Tests whether the `descendantSelector` node is a descendant of the
/// `ancestorSelector` node.
///
/// A node-tuple satisfies the constraint only if:
///
/// `$descendantSelectorNode->getAncestor($n)->isSame($ancestorSelectorNode)`
/// && `$descendantSelectorNode->getDepth()` > `$n`
///
/// would return true some some non-negative integer `$n`, where
/// `$descendantSelectorNode` is the node for `descendantSelector` and
/// `$ancestorSelectorNode` is the node for `ancestorSelector`.
pub trait DescendantNodeJoinConditionInterface: JoinConditionInterface {
    /// Gets the name of the descendant selector.
    ///
    /// Returns the selector name.
    fn get_descendant_selector_name(&self) -> &str;

    /// Gets the name of the ancestor selector.
    ///
    /// Returns the selector name.
    fn get_ancestor_selector_name(&self) -> &str;
}
