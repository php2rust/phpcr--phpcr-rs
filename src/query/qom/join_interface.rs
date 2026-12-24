//! `PHPCR\Query\QOM\JoinInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/JoinInterface.php

use std::sync::Arc;

use crate::query::qom::{JoinConditionInterface, SourceInterface};

/// Performs a join between two node-tuple sources.
pub trait JoinInterface: SourceInterface {
    /// Gets the left node-tuple source.
    ///
    /// Returns the left source.
    fn get_left(&self) -> &Arc<dyn SourceInterface>;

    /// Gets the right node-tuple source.
    ///
    /// Returns the right source.
    fn get_right(&self) -> &Arc<dyn SourceInterface>;

    /// Gets the join type.
    ///
    /// Returns one of `QueryObjectModelConstants.JCR_JOIN_TYPE_*`.
    fn get_join_type(&self) -> &str;

    /// Gets the join condition.
    ///
    /// Returns the join condition.
    fn get_join_condition(&self) -> &Arc<dyn JoinConditionInterface>;
}
