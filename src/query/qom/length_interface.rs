//! `PHPCR\Query\QOM\LengthInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/LengthInterface.php

use std::sync::Arc;

use crate::query::qom::{DynamicOperandInterface, PropertyValueInterface};

/// Evaluates to the length (or lengths, if multi-valued) of a property.
///
/// The length should be computed as though the `getLength` method of
/// `\PHPCR\PropertyInterface` were called.
///
/// If `propertyValue` evaluates to null, the Length operand also evaluates to
/// null.
pub trait LengthInterface: DynamicOperandInterface {
    /// Gets the property value for which to compute the length.
    ///
    /// Returns the property value.
    fn get_property_value(&self) -> &Arc<dyn PropertyValueInterface>;
}
