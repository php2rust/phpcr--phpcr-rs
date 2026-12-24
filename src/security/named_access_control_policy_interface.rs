//! `PHPCR\Security\NamedAccessControlPolicyInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/NamedAccessControlPolicyInterface.php

use crate::security::AccessControlPolicyInterface;

/// A `NamedAccessControlPolicy` is an opaque access control policy that is
/// described by a JCR name and optionally a description.
///
/// `NamedAccessControlPolicy` are immutable and can therefore be directly
/// applied to a node without additional configuration step.
pub trait NamedAccessControlPolicyInterface: AccessControlPolicyInterface {
    /// Returns the name of the access control policy, which is JCR name and
    /// should be unique among the choices applicable to any particular node.
    ///
    /// Returns the name of the access control policy. A JCR name.
    fn get_name(&self) -> String;
}
