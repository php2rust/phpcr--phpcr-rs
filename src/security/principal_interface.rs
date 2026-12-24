//! `PHPCR\Security\PrincipalInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/PrincipalInterface.php

use std::any::Any;
use std::fmt;

/// As there are no ACL standard interfaces in PHP this interface provides the
/// Principal interface similar to the java.security.Principal.
///
/// The Principal is any entity that can be assigned privileges. E.g. a
/// person, a role, a computer.
///
/// The reason to have this interface is that the PHPCR implementation needs
/// to store the principals and use them on later requests.
pub trait PrincipalInterface: Any + fmt::Debug + Send + Sync {
    /// Compares this principal to the passed object.
    ///
    /// Returns true if both this principal and the passed object match the
    /// same thing.
    ///
    /// This is necessary, as the same `hashCode` does not guarantee equality,
    /// and the === operator is too strict, as there could be two instances of
    /// the same principal.
    ///
    /// Returns true if the principal passed to the method is the same as this
    /// object.
    fn equals(&self, object: &dyn PrincipalInterface) -> bool;

    /// The hash code must be the same for the same principal.
    ///
    /// However it should be unique inside your application for different
    /// principals.
    ///
    /// Returns a hashcode for this principal.
    fn hash_code(&self) -> i64;

    /// Returns the name of this principal.
    ///
    /// Returns name of this principal.
    fn get_name(&self) -> String;
}
