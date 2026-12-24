//! `PHPCR\Query\QOM\ColumnInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/ColumnInterface.php

use std::any::Any;
use std::fmt;

/// Defines a column to include in the tabular view of query results.
///
/// If property is not specified, a column is included for each single-valued
/// non-residual property of the node type specified by the `nodeType`
/// attribute of selector.
///
/// If property is specified, `columnName` is required and used to name the
/// column in the tabular results. If property is not specified, `columnName`
/// must not be specified, and the included columns will be named
/// `"selector.propertyName"`.
pub trait ColumnInterface: Any + fmt::Debug + Send + Sync {
    /// Gets the name of the selector.
    ///
    /// Returns the selector name.
    fn get_selector_name(&self) -> &str;

    /// Gets the name of the property.
    ///
    /// Returns the property name, or null to include a column for each
    /// single-value non-residual property of the selector's node type.
    fn get_property_name(&self) -> Option<&str>;

    /// Gets the column name.
    ///
    /// Returns the column name; must be null if `getPropertyName` is null and
    /// contain the name for this column otherwise.
    fn get_column_name(&self) -> Option<&str>;
}
