//! `PHPCR\Retention\HoldInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Retention/HoldInterface.php

use std::any::Any;
use std::fmt;

/// Hold represents a hold that can be applied to an existing node in order to
/// prevent the node from being modified or removed.
///
/// The format and interpretation of the name are not specified. They are
/// application-dependent.
///
/// If `isDeep()` is true, the hold applies to the node and its entire
/// subgraph. Otherwise the hold applies to the node and its properties only.
pub trait HoldInterface: Any + fmt::Debug + Send + Sync {
    /// Returns true if this Hold is deep.
    ///
    /// Returns true if this Hold is deep.
    fn is_deep(&self) -> bool;

    /// Returns the name of this Hold.
    ///
    /// A JCR name.
    ///
    /// Returns the name of this Hold. A JCR name.
    fn get_name(&self) -> String;
}
