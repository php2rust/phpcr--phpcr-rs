//! `PHPCR\Query\QOM\JoinConditionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/JoinConditionInterface.php

use std::any::Any;
use std::fmt;

use crate::query::qom::{
    ChildNodeJoinConditionInterface, DescendantNodeJoinConditionInterface,
    EquiJoinConditionInterface, SameNodeJoinConditionInterface,
};

/// Filters the set of node-tuples formed from a join.
pub trait JoinConditionInterface: Any + fmt::Debug + Send + Sync {
    /// The object as the interface it implements (`$object instanceof ...`).
    fn kind(&self) -> JoinConditionKind<'_>;
}

/// The interfaces of the query object model that extend [`JoinConditionInterface`],
/// where PHP tests an object with `instanceof`.
#[derive(Debug, Clone, Copy)]
pub enum JoinConditionKind<'a> {
    /// `ChildNodeJoinConditionInterface`.
    ChildNodeJoinCondition(&'a dyn ChildNodeJoinConditionInterface),
    /// `DescendantNodeJoinConditionInterface`.
    DescendantNodeJoinCondition(&'a dyn DescendantNodeJoinConditionInterface),
    /// `EquiJoinConditionInterface`.
    EquiJoinCondition(&'a dyn EquiJoinConditionInterface),
    /// `SameNodeJoinConditionInterface`.
    SameNodeJoinCondition(&'a dyn SameNodeJoinConditionInterface),
    /// An object that implements none of them.
    Other,
}
