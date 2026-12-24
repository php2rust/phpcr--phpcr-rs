//! `PHPCR\Security\AccessControlManagerInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/AccessControlManagerInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::iter::Iter;
use crate::security::{AccessControlPolicyInterface, PrivilegeInterface};

/// The `AccessControlManager` object is accessed via
/// `SessionInterface::getAccessControlManager()`.
///
/// It provides methods for:
///
/// - Access control discovery
/// - Assigning access control policies
pub trait AccessControlManagerInterface: Any + fmt::Debug + Send + Sync {
    /// Gets privileges of an existing node identified by its path.
    ///
    /// Returns the privileges supported for absolute path `$absPath`, or, if
    /// `$absPath` is null, the privileges supported by the repository that
    /// are not associated with any particular node (for example, the
    /// privilege of being able to administer the node type registry).
    ///
    /// If `$absPath` is neither the absolute path of an accessible node nor
    /// null, then this method throws a `PathNotFoundException`.
    ///
    /// Note that this method does not return the privileges held by the
    /// current session, but rather the privileges supported by the
    /// repository. supports.
    ///
    /// - `abs_path`: the absolute path to a node the privileges shall be
    ///   fetched of
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if `$absPath` is non-null and either no
    ///   node exists at that path or the session does not have sufficient
    ///   access to retrieve a node at that path
    /// - `RepositoryException`: if another error occurs
    fn get_supported_privileges(
        &self,
        abs_path: Option<&str>,
    ) -> Result<Vec<Arc<dyn PrivilegeInterface>>, Thrown>;

    /// Returns the privilege with the specified `privilegeName`.
    ///
    /// - `privilege_name`: the name of an existing privilege
    ///
    /// Returns the Privilege with the specified name.
    ///
    /// # Errors
    ///
    /// - `AccessControlException`: if no privilege with the specified name
    ///   exists
    /// - `RepositoryException`: if another error occurs
    fn privilege_from_name(
        &self,
        privilege_name: &str,
    ) -> Result<Arc<dyn PrivilegeInterface>, Thrown>;

    /// Determines whether the session has a given set of privileges.
    ///
    /// Returns whether the session has the specified privileges for absolute
    /// path `$absPath`, which must be an existing node or, if `$absPath` is
    /// null, then whether the session has all the specified non-node-related
    /// privileges (such as being able administer the node type registry, for
    /// example).
    ///
    /// Testing an aggregate privilege is equivalent to testing each non
    /// aggregate privilege among the set returned by calling
    /// `PrivilegeInterface::getAggregatePrivileges()` for that privilege.
    ///
    /// The results reported by this method reflect the net effect of the
    /// currently applied control mechanisms. It does not reflect unsaved
    /// access control policies or unsaved access control entries. Changes to
    /// access control status caused by these mechanisms only take effect on
    /// `SessionInterface::save()` and are only then reflected in the results
    /// of the privilege test methods.
    ///
    /// - `abs_path`: the absolute path to a node the privileges shall be
    ///   fetched of
    ///
    /// Returns true if the session has the specified privileges; false
    /// otherwise.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve a node at that
    ///   location
    /// - `RepositoryException`: if another error occurs
    fn has_privileges(
        &self,
        abs_path: Option<&str>,
        privileges: &[Arc<dyn PrivilegeInterface>],
    ) -> Result<bool, Thrown>;

    /// Reads the privileges of the current session.
    ///
    /// Returns the privileges for the object specified by `$absPath`. If
    /// `$absPath` is the absolute path of an accessible node then the
    /// specified object is that node. If `$absPath` is null then the
    /// specified object is the repository as a whole and the privileges in
    /// question are those that are not associated with any particular node.
    /// This includes such privileges as being able administer the node type
    /// registry, for example.
    ///
    /// The returned privileges are those for which
    /// `AccessControlManagerInterface::hasPrivileges()` would return true.
    ///
    /// The results reported by the this method reflect the net effect of the
    /// currently applied control mechanisms. It does not reflect unsaved
    /// access control policies or unsaved access control entries. Changes to
    /// access control status caused by these mechanisms only take effect on
    /// `SessionInterface::save()` and are only then reflected in the results
    /// of the privilege test methods.
    ///
    /// - `abs_path`: the absolute path to a node the privileges shall be
    ///   fetched of or null to fetch non-node privileges
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if `$absPath` is non-null and no node at
    ///   `$absPath` exists or the session does not have sufficient access to
    ///   retrieve a node at that location
    /// - `RepositoryException`: if another error occurs
    fn get_privileges(
        &self,
        abs_path: Option<&str>,
    ) -> Result<Vec<Arc<dyn PrivilegeInterface>>, Thrown>;

    /// Gets the access control policies previously set.
    ///
    /// Returns the `AccessControlPolicy` objects that have been set to the
    /// object specified by `$absPath`. If `$absPath` is the absolute path of
    /// an accessible node then the specified object is that node. If
    /// `$absPath` is null then the specified object is the repository as a
    /// whole. If no policy has been set for the specified object, an empty
    /// array is returned. This method reflects the binding state, including
    /// transient policy modifications.
    ///
    /// Use `getEffectivePolicies()` in order to determine the policy that
    /// effectively applies to `$absPath`.
    ///
    /// - `abs_path`: the absolute path to a node the privileges shall be
    ///   fetched of or null to fetch non-node privileges
    ///
    /// Returns if no policy has been set the array is empty.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve a node at that
    ///   location
    /// - `AccessDeniedException`: if the session lacks `READ_ACCESS_CONTROL`
    ///   privilege for the `absPath` node
    /// - `RepositoryException`: if another error occurs
    fn get_policies(
        &self,
        abs_path: Option<&str>,
    ) -> Result<Vec<Arc<dyn AccessControlPolicyInterface>>, Thrown>;

    /// Gets the access control policies currently in effect.
    ///
    /// Returns the `AccessControlPolicy` objects that currently are in effect
    /// for the object specified by `$absPath`. If `$absPath` is the absolute
    /// path of an accessible node then the specified object is that node. If
    /// `$absPath` is null then the specified object is the repository as a
    /// whole.
    ///
    /// The policies returned by this method may include both those set
    /// through this API and implementation specific policies.
    ///
    /// - `abs_path`: the absolute path to the node of which privileges are
    ///   requested or null for non-node privileges
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve a node at that
    ///   location
    /// - `AccessDeniedException`: if the session lacks `READ_ACCESS_CONTROL`
    ///   privilege for the `absPath` node
    /// - `RepositoryException`: if another error occurs
    fn get_effective_policies(
        &self,
        abs_path: Option<&str>,
    ) -> Result<Vec<Arc<dyn AccessControlPolicyInterface>>, Thrown>;

    /// Returns the access control policies that are capable of being applied
    /// to the object specified by `$absPath`.
    ///
    /// If `$absPath` is the absolute path of an accessible node then the
    /// specified object is that node. If `$absPath` is null then the
    /// specified object is the repository as a whole.
    ///
    /// - `abs_path`: the absolute path to the node of which privileges are
    ///   requested or null for the repository as a whole
    ///
    /// Returns over the applicable access control policies implementing
    /// `SeekableIterator` and Countable. Keys have no meaning. Returns an
    /// empty iterator if no policies are applicable.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve a node at that
    ///   location
    /// - `AccessDeniedException`: if the session lacks `READ_ACCESS_CONTROL`
    ///   privilege for the `absPath` node
    /// - `RepositoryException`: if another error occurs
    fn get_applicable_policies(
        &self,
        abs_path: Option<&str>,
    ) -> Result<Iter<Arc<dyn AccessControlPolicyInterface>>, Thrown>;

    /// Binds the policy to the object specified by `$absPath`.
    ///
    /// If `$absPath` is the absolute path of an accessible node then the
    /// specified object is that node. If `$absPath` is null then the
    /// specified object is the repository as a whole.
    ///
    /// The behavior of `AccessControlManagerInterface::setPolicy()` differs
    /// depending on how the policy object was originally acquired.
    ///
    /// If the policy was acquired through
    /// `AccessControlManagerInterface::getApplicablePolicies()` then that
    /// policy object is added to the object specified by `$absPath`.
    ///
    /// On the other hand, if the policy was acquired through
    /// `AccessControlManagerInterface::getPolicies()` then that policy object
    /// (usually after being altered) replaces its former version on the node
    /// at `$absPath`.
    ///
    /// This is a session-write method and therefore the access control policy
    /// assignment is only dispatched on `Session::save()` and will only take
    /// effect upon persist.
    ///
    /// - `abs_path`: the absolute path to the node to which privileges are to
    ///   be set or null for the repository as a whole
    /// - `policy`: the `AccessControlPolicy` to be applied
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve a node at that
    ///   location
    /// - `AccessControlException`: if the policy is not applicable
    /// - `AccessDeniedException`: if the session lacks
    ///   `MODIFY_ACCESS_CONTROL` privilege for `$absPath`
    /// - `LockException`: if a lock prevents the assignment and this
    ///   implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `VersionException`: if the object specified by `$absPath` is a node
    ///   in the read-only state (due to a checked-in) node and this
    ///   implementation performs this validation immediately
    /// - `RepositoryException`: if another error occurs
    fn set_policy(
        &self,
        abs_path: Option<&str>,
        policy: &Arc<dyn AccessControlPolicyInterface>,
    ) -> Result<(), Thrown>;

    /// Removes the specified `AccessControlPolicy` from the object specified
    /// by `$absPath`.
    ///
    /// If `$absPath` is the absolute path of an accessible node then the
    /// specified object is that node. If `$absPath` is null then the
    /// specified object is the repository as a whole.
    ///
    /// An `AccessControlPolicyInterface` can only be removed if it was
    /// earlier bound to the specified object through this API. The effect of
    /// the removal only takes place upon `SessionInterface::save()`. Note,
    /// that an implementation default or any other effective
    /// `AccessControlPolicyInterface` that has not been applied through this
    /// API may never be removed using this method.
    ///
    /// - `abs_path`: the absolute path to the node from which privileges are
    ///   removed or null for the repository as a whole
    /// - `policy`: the policy to be removed
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve a node at that
    ///   location
    /// - `AccessControlException`: if the policy to remove does not exist at
    ///   the node at `absPath`
    /// - `AccessDeniedException`: if the session lacks
    ///   `MODIFY_ACCESS_CONTROL` privilege for the `absPath` node
    /// - `LockException`: if `$absPath` specifies a locked node and this
    ///   implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `VersionException`: if `$absPath` specifies a node that is read-only
    ///   due to a checked-in node and this implementation performs this
    ///   validation immediately instead of waiting until save
    /// - `RepositoryException`: if another error occurs
    fn remove_policy(
        &self,
        abs_path: Option<&str>,
        policy: &Arc<dyn AccessControlPolicyInterface>,
    ) -> Result<(), Thrown>;
}
