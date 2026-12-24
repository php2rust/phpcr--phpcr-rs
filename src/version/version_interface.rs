//! `PHPCR\Version\VersionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Version/VersionInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::NodeInterface;
use crate::version::VersionHistoryInterface;

/// A Version object wraps an `nt:version` node.
///
/// It provides convenient access to version information.
pub trait VersionInterface: NodeInterface {
    /// Returns the `VersionHistory` that contains this Version.
    ///
    /// Returns the `VersionHistory` that contains this Version.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_containing_history(&self) -> Result<Arc<dyn VersionHistoryInterface>, Thrown>;

    /// Returns the date this version was created.
    ///
    /// This corresponds to the value of the `jcr:created` property in the
    /// `nt:version` node that represents this version.
    ///
    /// Returns the creation date.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_created(&self) -> Result<Value, Thrown>;

    /// Get the next linear successor version of this version.
    ///
    /// Assuming that this Version object was acquired through a Workspace
    /// `$w` and is within the `VersionHistory` `$h`, this method returns the
    /// successor of this version along the same line of descent as is
    /// returned by `$h->getAllLinearVersions()` where `$h` was also acquired
    /// through `$w`.
    ///
    /// Note that under simple versioning the behavior of this method is
    /// equivalent to getting the unique successor (if any) of this version.
    ///
    /// Returns a Version or null if no linear successor exists.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_linear_successor(&self) -> Result<Option<Arc<dyn VersionInterface>>, Thrown>;

    /// Returns the successor versions of this version.
    ///
    /// This corresponds to returning all the `nt:version` nodes referenced by
    /// the `jcr:successors` multi-value property in the `nt:version` node
    /// that represents this version.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_successors(&self) -> Result<Vec<Arc<dyn VersionInterface>>, Thrown>;

    /// Get the next linear predecessor version of this version.
    ///
    /// Assuming that this Version object was acquired through a Workspace
    /// `$w` and is within the `VersionHistory` `$h`, this method returns the
    /// predecessor of this version along the same line of descent as is
    /// returned by `$h->getAllLinearVersions()` where `$h` was also acquired
    /// through `$w`.
    ///
    /// Note that under simple versioning the behavior of this method is
    /// equivalent to getting the unique predecessor (if any) of this version.
    ///
    /// Returns a Version or null if no linear predecessor exists.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_linear_predecessor(&self) -> Result<Option<Arc<dyn VersionInterface>>, Thrown>;

    /// Returns the predecessor versions of this version.
    ///
    /// In both simple and full versioning repositories, this method returns
    /// the predecessor versions of this version. This corresponds to
    /// returning all the `nt:version` nodes whose `jcr:successors` property
    /// includes a reference to the `nt:version` node that represents this
    /// version.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_predecessors(&self) -> Result<Vec<Arc<dyn VersionInterface>>, Thrown>;

    /// Returns a snapshot of the node as it was at this version.
    ///
    /// All properties are at under their original names except for uuid,
    /// `primaryType` and `mixinTypes`. The frozen node has his own uuid, and
    /// is of type `nt:frozenNode`. The original values at the time of the
    /// snapshots are provided as `jcr:frozenUuid`, `jcr:frozenPrimaryType`,
    /// `jcr:frozenMixinTypes`
    ///
    /// Returns a Node object.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_frozen_node(&self) -> Result<Arc<dyn NodeInterface>, Thrown>;
}
