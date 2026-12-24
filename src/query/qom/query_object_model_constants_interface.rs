//! `PHPCR\Query\QOM\QueryObjectModelConstantsInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/QueryObjectModelConstantsInterface.php

/// An inner join.
pub const JCR_JOIN_TYPE_INNER: &str = "jcr.join.type.inner";

/// A left-outer join.
pub const JCR_JOIN_TYPE_LEFT_OUTER: &str = "jcr.join.type.left.outer";

/// A right-outer join.
pub const JCR_JOIN_TYPE_RIGHT_OUTER: &str = "jcr.join.type.right.outer";

/// The '=' comparison operator.
pub const JCR_OPERATOR_EQUAL_TO: &str = "jcr.operator.equal.to";

/// The '!=' comparison operator.
pub const JCR_OPERATOR_NOT_EQUAL_TO: &str = "jcr.operator.not.equal.to";

/// The '<' comparison operator.
pub const JCR_OPERATOR_LESS_THAN: &str = "jcr.operator.less.than";

/// The '<=' comparison operator.
pub const JCR_OPERATOR_LESS_THAN_OR_EQUAL_TO: &str = "jcr.operator.less.than.or.equal.to";

/// The '>' comparison operator.
pub const JCR_OPERATOR_GREATER_THAN: &str = "jcr.operator.greater.than";

/// The '>=' comparison operator.
pub const JCR_OPERATOR_GREATER_THAN_OR_EQUAL_TO: &str = "jcr.operator.greater.than.or.equal.to";

/// The 'like' comparison operator.
pub const JCR_OPERATOR_LIKE: &str = "jcr.operator.like";

/// Ascending order.
pub const JCR_ORDER_ASCENDING: &str = "jcr.order.ascending";

/// Descending order.
pub const JCR_ORDER_DESCENDING: &str = "jcr.order.descending";
