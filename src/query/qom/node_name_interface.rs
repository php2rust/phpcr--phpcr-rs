//! `PHPCR\Query\QOM\NodeNameInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/NodeNameInterface.php

use crate::query::qom::DynamicOperandInterface;

/// Evaluates to a NAME value equal to the namespace-qualified name of a node.
pub trait NodeNameInterface: DynamicOperandInterface {
    /// Gets the name of the selector against which to evaluate this operand.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;
}
