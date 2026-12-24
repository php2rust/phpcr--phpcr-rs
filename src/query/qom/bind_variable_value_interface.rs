//! `PHPCR\Query\QOM\BindVariableValueInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/BindVariableValueInterface.php

use crate::query::qom::StaticOperandInterface;

/// Evaluates to the value of a bind variable.
pub trait BindVariableValueInterface: StaticOperandInterface {
    /// Gets the name of the bind variable.
    ///
    /// Returns the bind variable name.
    fn get_bind_variable_name(&self) -> &str;
}
