//! `PHPCR\Query\QOM\AndInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/AndInterface.php

use std::sync::Arc;

use crate::query::qom::ConstraintInterface;

/// Performs a logical conjunction of two other constraints.
///
/// To satisfy the And constraint, a node-tuple must satisfy both constraint1
/// and constraint2.
pub trait AndInterface: ConstraintInterface {
    /// Gets the first constraint.
    ///
    /// Returns the constraint.
    fn get_constraint1(&self) -> &Arc<dyn ConstraintInterface>;

    /// Gets the second constraint.
    ///
    /// Returns the constraint.
    fn get_constraint2(&self) -> &Arc<dyn ConstraintInterface>;
}
