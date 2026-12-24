//! `PHPCR\Query\QOM\OperandInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/OperandInterface.php

use std::any::Any;
use std::fmt;

use crate::query::qom::{
    BindVariableValueInterface, FullTextSearchScoreInterface, LengthInterface, LiteralInterface,
    LowerCaseInterface, NodeLocalNameInterface, NodeNameInterface, PropertyValueInterface,
    UpperCaseInterface,
};

/// An operand to a binary operation specified by a Comparison.
pub trait OperandInterface: Any + fmt::Debug + Send + Sync {
    /// The object as the interface it implements (`$object instanceof ...`).
    fn kind(&self) -> OperandKind<'_>;
}

/// The interfaces of the query object model that extend [`OperandInterface`],
/// where PHP tests an object with `instanceof`.
#[derive(Debug, Clone, Copy)]
pub enum OperandKind<'a> {
    /// `FullTextSearchScoreInterface`.
    FullTextSearchScore(&'a dyn FullTextSearchScoreInterface),
    /// `LengthInterface`.
    Length(&'a dyn LengthInterface),
    /// `LowerCaseInterface`.
    LowerCase(&'a dyn LowerCaseInterface),
    /// `NodeLocalNameInterface`.
    NodeLocalName(&'a dyn NodeLocalNameInterface),
    /// `NodeNameInterface`.
    NodeName(&'a dyn NodeNameInterface),
    /// `PropertyValueInterface`.
    PropertyValue(&'a dyn PropertyValueInterface),
    /// `UpperCaseInterface`.
    UpperCase(&'a dyn UpperCaseInterface),
    /// `BindVariableValueInterface`.
    BindVariableValue(&'a dyn BindVariableValueInterface),
    /// `LiteralInterface`.
    Literal(&'a dyn LiteralInterface),
    /// An object that implements none of them.
    Other,
}
