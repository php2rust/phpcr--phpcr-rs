//! `PHPCR\Query\QOM\UpperCaseInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/UpperCaseInterface.php

use std::sync::Arc;

use crate::query::qom::DynamicOperandInterface;

/// Evaluates to the upper-case string value (or values, if multi-valued) of
/// operand.
///
/// If operand does not evaluate to a string value, its value is first
/// converted to a string.
///
/// If operand evaluates to null, the `UpperCase` operand also evaluates to
/// null.
pub trait UpperCaseInterface: DynamicOperandInterface {
    /// Gets the operand whose value is converted to a upper-case string.
    ///
    /// Returns the operand.
    fn get_operand(&self) -> &Arc<dyn DynamicOperandInterface>;
}
