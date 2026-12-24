//! `PHPCR\Query\QOM\OrderingInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/OrderingInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use crate::query::qom::DynamicOperandInterface;

/// Determines the relative order of two node-tuples by evaluating operand for
/// each.
///
/// For a first node-tuple, nt1, for which operand evaluates to v1, and a
/// second node-tuple, nt2, for which operand evaluates to v2:
///
/// If order is Ascending, then:
///
/// - if either v1 is null, v2 is null, or both v1 and v2 are null, the
///   relative order of nt1 and nt2 isimplementation determined, otherwise
/// - if v1 is a different property type than v2, the relative order of nt1
///   and nt2 is implementation determined, otherwise
/// - if v1 is ordered before v2, then nt1 precedes nt2, otherwise
/// - if v1 is ordered after v2, then nt2 precedes nt1, otherwise the relative
///   order of nt1 and nt2 is implementation determined and may be arbitrary.
///
/// Otherwise, if order is Descending, then:
///
/// - if either v1 is null, v2 is null, or both v1 and v2 are null, the
///   relative order of nt1 and nt2 is implementation determined, otherwise
/// - if v1 is a different property type than v2, the relative order of nt1
///   and nt2 is implementation determined, otherwise
/// - if v1 is ordered before v2, then nt2 precedes nt1, otherwise
/// - if v1 is ordered after v2, then nt1 precedes nt2, otherwise the relative
///   order of nt1 and nt2 is implementation determined and may be arbitrary.
pub trait OrderingInterface: Any + fmt::Debug + Send + Sync {
    /// The operand by which to order.
    ///
    /// Returns the operand.
    fn get_operand(&self) -> &Arc<dyn DynamicOperandInterface>;

    /// Gets the order.
    ///
    /// Returns either `QueryObjectModelConstants.JCR_ORDER_ASCENDING` or
    /// `QueryObjectModelConstants.JCR_ORDER_DESCENDING`.
    fn get_order(&self) -> &str;
}
