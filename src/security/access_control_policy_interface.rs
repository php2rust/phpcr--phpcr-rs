//! `PHPCR\Security\AccessControlPolicyInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/AccessControlPolicyInterface.php

use std::any::Any;
use std::fmt;

/// The `AccessControlPolicyInterface` is a marker interface for all kind of
/// access control policies.
///
/// This API defines two subinterfaces:
///
/// - `NamedAccessControlPolicyInterface`
/// - `AccessControlListInterface`
pub trait AccessControlPolicyInterface: Any + fmt::Debug + Send + Sync {}
