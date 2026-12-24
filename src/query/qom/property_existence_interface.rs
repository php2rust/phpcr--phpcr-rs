//! `PHPCR\Query\QOM\PropertyExistenceInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/PropertyExistenceInterface.php

use crate::query::qom::ConstraintInterface;

/// Tests the existence of a property.
///
/// A node-tuple satisfies the constraint if the selector node has a property
/// named property.
pub trait PropertyExistenceInterface: ConstraintInterface {
    /// Gets the name of the selector against which to apply this constraint.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;

    /// Gets the name of the property.
    ///
    /// Returns the property name.
    fn get_property_name(&self) -> &str;
}
