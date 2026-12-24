//! `PHPCR\Query\QOM\SourceInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/SourceInterface.php

use std::any::Any;
use std::fmt;

use crate::query::qom::{JoinInterface, SelectorInterface};

/// Evaluates to a set of node-tuples.
pub trait SourceInterface: Any + fmt::Debug + Send + Sync {
    /// The object as the interface it implements (`$object instanceof ...`).
    fn kind(&self) -> SourceKind<'_>;
}

/// The interfaces of the query object model that extend [`SourceInterface`],
/// where PHP tests an object with `instanceof`.
#[derive(Debug, Clone, Copy)]
pub enum SourceKind<'a> {
    /// `JoinInterface`.
    Join(&'a dyn JoinInterface),
    /// `SelectorInterface`.
    Selector(&'a dyn SelectorInterface),
    /// An object that implements none of them.
    Other,
}
