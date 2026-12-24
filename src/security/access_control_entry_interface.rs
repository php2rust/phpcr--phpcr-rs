//! `PHPCR\Security\AccessControlEntryInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/AccessControlEntryInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::iter::Iter;
use crate::security::{PrincipalInterface, PrivilegeInterface};

/// An `AccessControlEntryInterface` represents the association of one or more
/// `PrivilegeInterface` objects with a specific principal.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. Concrete `AccessControlEntry` have to implement either
/// `\RecursiveIterator` or `\Iterator`. The iterator is equivalent to
/// `getPrivileges()`, returning a list of `PrivilegeInterface`. The iterator
/// keys have no significant meaning.
pub trait AccessControlEntryInterface: Any + fmt::Debug + Send + Sync {
    /// Returns the principal associated with this access control entry.
    fn get_principal(&self) -> Result<Arc<dyn PrincipalInterface>, Thrown>;

    /// Returns the privileges associated with this access control entry.
    ///
    /// Returns an array of Privileges.
    fn get_privileges(&self) -> Result<Vec<Arc<dyn PrivilegeInterface>>, Thrown>;

    /// `foreach` over the object: the privileges of the entry.
    fn get_iterator(&self) -> Result<Iter<Arc<dyn PrivilegeInterface>>, Thrown>;
}
