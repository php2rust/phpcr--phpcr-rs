//! `PHPCR\Query\QOM\StaticOperandInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/StaticOperandInterface.php

use crate::query::qom::OperandInterface;

/// An operand whose value can be determined from static analysis of the
/// query, prior to its evaluation.
pub trait StaticOperandInterface: OperandInterface {}
