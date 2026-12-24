//! `PHPCR\Security\AccessControlListInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/AccessControlListInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::iter::Iter;
use crate::security::{
    AccessControlEntryInterface, AccessControlPolicyInterface, PrincipalInterface,
    PrivilegeInterface,
};

/// The `AccessControlListInterface` is an `AccessControlPolicyInterface`
/// representing a list of access control entries.
///
/// It is mutable before being set to the `AccessControlManagerInterface` and
/// consequently defines methods to read and mutate the list i.e. to get, add
/// or remove individual `AccessControlEntryInterface` instances.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. `AccessControlList` has to implement either `\RecursiveIterator`
/// or `\Iterator`. The iterator is equivalent to `getAccessControlEntries()`
/// returning `AccessControlEntryInterface` instances. The iterator keys have
/// no significant meaning.
pub trait AccessControlListInterface: AccessControlPolicyInterface {
    /// Returns all access control entries present with this policy.
    ///
    /// This method is only guaranteed to return an access control entry
    /// object if that access control entry object has been assigned through
    /// this API.
    ///
    /// Returns all `AccessControlEntries` present with this policy.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: - if an error occurs
    fn get_access_control_entries(
        &self,
    ) -> Result<Vec<Arc<dyn AccessControlEntryInterface>>, Thrown>;

    /// Registers an access control entry object to the registry.
    ///
    /// Adds an access control entry to this policy consisting of the
    /// specified principal and the specified privileges. This method returns
    /// true if this policy was modified, false otherwise.
    ///
    /// How the entries are grouped within the list is an implementation
    /// detail. An implementation may e.g. combine the specified privileges
    /// with those added by a previous call to `addAccessControlEntry` for the
    /// same Principal. However, a call to `addAccessControlEntry` for a given
    /// Principal can never remove a Privilege added by a previous call.
    ///
    /// The modification does not take effect until this policy has been set
    /// to a node by calling `AccessControlManagerInterface::setPolicy()` and
    /// `Session::save` is performed.
    ///
    /// - `principal`: the entity that should have this privilege
    ///
    /// Returns true if this policy was modify; false otherwise.
    ///
    /// # Errors
    ///
    /// - `AccessControlException`: if the specified principal or any of the
    ///   privileges does not exist or if some other access control related
    ///   exception occurs
    /// - `RepositoryException`: - if another error occurs
    fn add_access_control_entry(
        &self,
        principal: &Arc<dyn PrincipalInterface>,
        privileges: &[Arc<dyn PrivilegeInterface>],
    ) -> Result<bool, Thrown>;

    /// Removes the specified access control entry object from this policy.
    ///
    /// Only exactly those entries obtained through `getAccessControlEntries`
    /// can be removed. This method does not take effect until this policy has
    /// been re-assigned to a node by calling
    /// `AccessControlManagerInterface::setPolicy()` and save is performed.
    ///
    /// - `ace`: the access control entry to be removed
    ///
    /// # Errors
    ///
    /// - `AccessControlException`: if the specified entry is not present on
    ///   the specified node
    /// - `RepositoryException`: if another error occurs
    fn remove_access_control_entry(
        &self,
        ace: &Arc<dyn AccessControlEntryInterface>,
    ) -> Result<(), Thrown>;

    /// `foreach` over the object: the entries of the list.
    fn get_iterator(&self) -> Result<Iter<Arc<dyn AccessControlEntryInterface>>, Thrown>;
}
