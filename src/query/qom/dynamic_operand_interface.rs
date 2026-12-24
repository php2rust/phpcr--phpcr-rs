//! `PHPCR\Query\QOM\DynamicOperandInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/DynamicOperandInterface.php

use crate::query::qom::OperandInterface;

/// An operand whose value can only be determined in evaluating the query.
pub trait DynamicOperandInterface: OperandInterface {}
