//! `PHPCR\Query\QOM\NotInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/NotInterface.php

use std::sync::Arc;

use crate::query::qom::ConstraintInterface;

/// Performs a logical negation of another constraint.
///
/// To satisfy the Not constraint, the node-tuple must not satisfy constraint.
pub trait NotInterface: ConstraintInterface {
    /// Gets the constraint negated by this Not constraint.
    ///
    /// Returns the constraint.
    fn get_constraint(&self) -> &Arc<dyn ConstraintInterface>;
}
