//! `PHPCR\Query\QOM\NodeLocalNameInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/NodeLocalNameInterface.php

use crate::query::qom::DynamicOperandInterface;

/// Evaluates to a NAME value equal to the local (unprefixed) name of a node.
pub trait NodeLocalNameInterface: DynamicOperandInterface {
    /// Gets the name of the selector against which to evaluate this operand.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;
}
