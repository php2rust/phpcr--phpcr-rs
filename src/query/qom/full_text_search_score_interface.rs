//! `PHPCR\Query\QOM\FullTextSearchScoreInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/FullTextSearchScoreInterface.php

use crate::query::qom::DynamicOperandInterface;

/// Evaluates to a DOUBLE value equal to the full-text search score of a node.
///
/// Full-text search score ranks a selector's nodes by their relevance to the
/// `fullTextSearchExpression` specified in a `FullTextSearch`. The values to
/// which `FullTextSearchScore` evaluates and the interpretation of those
/// values are implementation specific. `FullTextSearchScore` may evaluate to
/// a constant value in a repository that does not support full-text search
/// scoring or has no full-text indexed properties.
pub trait FullTextSearchScoreInterface: DynamicOperandInterface {
    /// Gets the name of the selector against which to evaluate this operand.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;
}
