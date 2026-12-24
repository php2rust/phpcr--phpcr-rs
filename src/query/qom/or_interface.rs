//! `PHPCR\Query\QOM\OrInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/OrInterface.php

use std::sync::Arc;

use crate::query::qom::ConstraintInterface;

/// Performs a logical disjunction of two other constraints.
///
/// To satisfy the Or constraint, the node-tuple must either:
///
/// - satisfy constraint1 but not constraint2, or
/// - satisfy constraint2 but not constraint1, or
/// - satisfy both constraint1 and constraint2.
pub trait OrInterface: ConstraintInterface {
    /// Gets the first constraint.
    ///
    /// Returns the constraint.
    fn get_constraint1(&self) -> &Arc<dyn ConstraintInterface>;

    /// Gets the second constraint.
    ///
    /// Returns the constraint.
    fn get_constraint2(&self) -> &Arc<dyn ConstraintInterface>;
}
