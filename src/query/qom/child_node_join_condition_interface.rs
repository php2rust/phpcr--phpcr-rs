//! `PHPCR\Query\QOM\ChildNodeJoinConditionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/ChildNodeJoinConditionInterface.php

use crate::query::qom::JoinConditionInterface;

/// Tests whether the `childSelector` node is a child of the `parentSelector`
/// node.
///
/// A node-tuple satisfies the constraint only if:
/// `$childSelectorNode->getParent()->isSame($parentSelectorNode)` would
/// return true, where `$childSelectorNode` is the node for `childSelector`
/// and `$parentSelectorNode` is the node for `parentSelector`.
pub trait ChildNodeJoinConditionInterface: JoinConditionInterface {
    /// Gets the name of the child selector.
    ///
    /// Returns the selector name.
    fn get_child_selector_name(&self) -> &str;

    /// Gets the name of the parent selector.
    ///
    /// Returns the selector name.
    fn get_parent_selector_name(&self) -> &str;
}
