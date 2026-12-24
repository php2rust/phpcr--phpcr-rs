//! `PHPCR\Query\QOM\LowerCaseInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/LowerCaseInterface.php

use std::sync::Arc;

use crate::query::qom::DynamicOperandInterface;

/// Evaluates to the lower-case string value (or values, if multi-valued) of
/// operand.
///
/// If operand does not evaluate to a string value, its value is first
/// converted to a string.
///
/// If operand evaluates to null, the `LowerCase` operand also evaluates to
/// null.
pub trait LowerCaseInterface: DynamicOperandInterface {
    /// Gets the operand whose value is converted to a lower-case string.
    ///
    /// Returns the operand.
    fn get_operand(&self) -> &Arc<dyn DynamicOperandInterface>;
}
