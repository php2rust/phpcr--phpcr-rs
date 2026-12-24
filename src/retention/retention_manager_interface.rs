//! `PHPCR\Retention\RetentionManagerInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Retention/RetentionManagerInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::retention::{HoldInterface, RetentionPolicyInterface};

/// The `RetentionManager` object is accessed via
/// `SessionInterface::getRetentionManager()`.
pub trait RetentionManagerInterface: Any + fmt::Debug + Send + Sync {
    /// Returns all hold objects that have been added through this API to the
    /// existing node at `$absPath`.
    ///
    /// If no hold has been set before, this method returns an empty array.
    ///
    /// - `abs_path`: the absolute path to a node
    ///
    /// Returns All holds that have been added to the existing node at
    /// `absPath` through this API. Empty array if no hold has been set.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `absPath` exists or the
    ///   session does not have sufficient access to retrieve the node
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to retrieve the holds
    /// - `RepositoryException`: if another error occurs
    fn get_holds(&self, abs_path: &str) -> Result<Vec<Arc<dyn HoldInterface>>, Thrown>;

    /// Places a hold on the existing node at `$absPath`.
    ///
    /// If `$isDeep` is true the hold applies to this node and its subgraph.
    /// The hold does not take effect until a save is performed. A node may
    /// have more than one hold. The format and interpretation of the name are
    /// not specified. They are application-dependent.
    ///
    /// - `abs_path`: the absolute path to a node
    /// - `name`: an application-dependent string
    /// - `is_deep`: a boolean indicating if the hold applies to the subgraph
    ///
    /// Returns the Hold applied.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve the node
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to perform the operation
    /// - `LockException`: if a lock applies at the node at `$absPath` and
    ///   this implementation performs this validation immediately
    /// - `VersionException`: if the node at `$absPath` is read-only due to a
    ///   checked-in node and this implementation performs this validation
    ///   immediately
    /// - `RepositoryException`: if another error occurs
    fn add_hold(
        &self,
        abs_path: &str,
        name: &str,
        is_deep: bool,
    ) -> Result<Arc<dyn HoldInterface>, Thrown>;

    /// Removes the specified hold from the node at `$absPath`.
    ///
    /// The removal does not take effect until a save is performed.
    ///
    /// - `abs_path`: an absolute path
    /// - `hold`: the hold to be removed
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve the node
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to perform the operation
    /// - `LockException`: if a lock applies at the node at `$absPath` and
    ///   this implementation performs this validation immediately
    /// - `VersionException`: if the node at `$absPath` is read-only due to a
    ///   checked-in node and this implementation performs this validation
    ///   immediately
    /// - `RepositoryException`: if another error occurs
    fn remove_hold(&self, abs_path: &str, hold: &Arc<dyn HoldInterface>) -> Result<(), Thrown>;

    /// Gets the retention policy of a node identified by its path.
    ///
    /// Returns the retention policy that has been set using
    /// `setRetentionPolicy()` on the node at `$absPath` or null if no policy
    /// has been set.
    ///
    /// - `abs_path`: an absolute path to an existing node
    ///
    /// Returns the retention policy that applies to the existing node at
    /// `$absPath` or null if no policy applies.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve the node
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to retrieve the policy
    /// - `RepositoryException`: if another error occurs
    fn get_retention_policy(
        &self,
        abs_path: &str,
    ) -> Result<Option<Arc<dyn RetentionPolicyInterface>>, Thrown>;

    /// Sets a retention policy of a node identified by the given path.
    ///
    /// Sets the retention policy of the node at `$absPath` to that defined in
    /// the specified policy node. Interpretation and enforcement of this
    /// policy is an implementation issue. In any case the policy does does
    /// not take effect until a save is performed.
    ///
    /// - `abs_path`: an absolute path to an existing node
    /// - `retention_policy`: a retention policy
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve the node
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to perform the operation
    /// - `LockException`: if a lock applies at the node at `$absPath` and
    ///   this implementation performs this validation immediately
    /// - `VersionException`: if the node at `$absPath` is read-only due to a
    ///   checked-in node and this implementation performs this validation
    ///   immediately
    /// - `RepositoryException`: if another error occurs
    fn set_retention_policy(
        &self,
        abs_path: &str,
        retention_policy: &Arc<dyn RetentionPolicyInterface>,
    ) -> Result<(), Thrown>;

    /// Removes a previously set retention policy.
    ///
    /// Causes the current retention policy on the node at `$absPath` to no
    /// longer apply. The removal does not take effect until a save is
    /// performed.
    ///
    /// - `abs_path`: an absolute path to an existing node
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node at `$absPath` exists or the
    ///   session does not have sufficient access to retrieve the node
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to perform the operation
    /// - `LockException`: if a lock applies at the node at `$absPath` and
    ///   this implementation performs this validation immediately
    /// - `VersionException`: if the node at `$absPath` is read-only due to a
    ///   checked-in node and this implementation performs this validation
    ///   immediately
    /// - `RepositoryException`: if another error occurs
    fn remove_retention_policy(&self, abs_path: &str) -> Result<(), Thrown>;
}
