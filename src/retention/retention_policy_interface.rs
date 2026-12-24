//! `PHPCR\Retention\RetentionPolicyInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Retention/RetentionPolicyInterface.php

use std::any::Any;
use std::fmt;

/// A `RetentionPolicy` is an object with a name and an optional description.
pub trait RetentionPolicyInterface: Any + fmt::Debug + Send + Sync {
    /// Returns the name of the retention policy.
    ///
    /// A JCR name.
    ///
    /// Returns the name of the access control policy. A JCR name.
    fn get_name(&self) -> String;
}
