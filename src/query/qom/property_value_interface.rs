//! `PHPCR\Query\QOM\PropertyValueInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/PropertyValueInterface.php

use crate::query::qom::DynamicOperandInterface;

/// Evaluates to the value (or values, if multi-valued) of a property.
///
/// If, for a node-tuple, the selector node does not have a property named
/// property, the operand evaluates to null.
///
/// The query is invalid if:
///
/// - selector is not the name of a selector in the query
/// - property is not a syntactically valid JCR name
pub trait PropertyValueInterface: DynamicOperandInterface {
    /// Gets the name of the selector against which to evaluate this operand.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;

    /// Gets the name of the property.
    ///
    /// Returns the property name.
    fn get_property_name(&self) -> &str;
}
