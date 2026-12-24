//! `PHPCR\Query\QOM\LiteralInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/LiteralInterface.php

use php2rs_compatibility_tools::value::Value;

use crate::query::qom::StaticOperandInterface;

/// Evaluates to a literal value.
pub trait LiteralInterface: StaticOperandInterface {
    /// Gets the value of the literal.
    ///
    /// Returns the literal value.
    fn get_literal_value(&self) -> &Value;
}
