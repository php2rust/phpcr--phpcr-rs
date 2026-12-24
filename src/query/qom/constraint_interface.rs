//! `PHPCR\Query\QOM\ConstraintInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/ConstraintInterface.php

use std::any::Any;
use std::fmt;

use crate::query::qom::{
    AndInterface, ChildNodeInterface, ComparisonInterface, DescendantNodeInterface,
    FullTextSearchInterface, NotInterface, OrInterface, PropertyExistenceInterface,
    SameNodeInterface,
};

/// Filters the set of node-tuples formed by evaluating the query's selectors
/// and the joins between them.
///
/// To be included in the query results, a node-tuple must satisfy the
/// constraint.
pub trait ConstraintInterface: Any + fmt::Debug + Send + Sync {
    /// The object as the interface it implements (`$object instanceof ...`).
    fn kind(&self) -> ConstraintKind<'_>;
}

/// The interfaces of the query object model that extend [`ConstraintInterface`],
/// where PHP tests an object with `instanceof`.
#[derive(Debug, Clone, Copy)]
pub enum ConstraintKind<'a> {
    /// `AndInterface`.
    And(&'a dyn AndInterface),
    /// `ChildNodeInterface`.
    ChildNode(&'a dyn ChildNodeInterface),
    /// `ComparisonInterface`.
    Comparison(&'a dyn ComparisonInterface),
    /// `DescendantNodeInterface`.
    DescendantNode(&'a dyn DescendantNodeInterface),
    /// `FullTextSearchInterface`.
    FullTextSearch(&'a dyn FullTextSearchInterface),
    /// `NotInterface`.
    Not(&'a dyn NotInterface),
    /// `OrInterface`.
    Or(&'a dyn OrInterface),
    /// `PropertyExistenceInterface`.
    PropertyExistence(&'a dyn PropertyExistenceInterface),
    /// `SameNodeInterface`.
    SameNode(&'a dyn SameNodeInterface),
    /// An object that implements none of them.
    Other,
}
