//! `PHPCR\Query\QOM\EquiJoinConditionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/EquiJoinConditionInterface.php

use crate::query::qom::JoinConditionInterface;

/// Tests whether the value of a property in a first selector is equal to the
/// value of a property in a second selector.
///
/// A node-tuple satisfies the constraint only if: selector1 has a property
/// named property1, and selector2 has a property named property2, and the
/// value of property1 equals the value of property2
pub trait EquiJoinConditionInterface: JoinConditionInterface {
    /// Gets the name of the first selector.
    ///
    /// Returns the selector name.
    fn get_selector1_name(&self) -> &str;

    /// Gets the property name in the first selector.
    ///
    /// Returns the property name.
    fn get_property1_name(&self) -> &str;

    /// Gets the name of the second selector.
    ///
    /// Returns the selector name.
    fn get_selector2_name(&self) -> &str;

    /// Gets the property name in the second selector.
    ///
    /// Returns the property name.
    fn get_property2_name(&self) -> &str;
}
