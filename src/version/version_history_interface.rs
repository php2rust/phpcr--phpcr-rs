//! `PHPCR\Version\VersionHistoryInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Version/VersionHistoryInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::NodeInterface;
use crate::iter::NamedIter;
use crate::version::VersionInterface;

/// A `VersionHistory` object wraps an `nt:versionHistory` node.
///
/// It provides convenient access to version history information.
///
/// Note: As this extends `NodeInterface`, foreach still iterates over the
/// children and not over versions. If you want to use a foreach, you can use
/// `getAllVersions()` to retrieve an iterator over versions.
pub trait VersionHistoryInterface: NodeInterface {
    /// Returns the identifier of the versionable node for which this is the
    /// version history.
    ///
    /// Returns the identifier of the versionable node for which this is the
    /// version history.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_versionable_identifier(&self) -> Result<String, Thrown>;

    /// Returns the root version of this version history.
    ///
    /// Returns a Version object.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_root_version(&self) -> Result<Arc<dyn VersionInterface>, Thrown>;

    /// This method returns an iterator over all the versions in the line of
    /// descent from the root version to that base version within this history
    /// that is bound to the workspace through which this `VersionHistory` was
    /// accessed.
    ///
    /// Within a version history H, B is the base version bound to workspace W
    /// if and only if there exists a versionable node N in W whose version
    /// history is H and B is the base version of N.
    ///
    /// The line of descent from version V1 to V2, where V2 is a successor of
    /// V1, is the ordered list of versions starting with V1 and proceeding
    /// through each direct successor to V2.
    ///
    /// The versions are returned in order of creation date, from oldest to
    /// newest.
    ///
    /// Note that in a simple versioning repository the behavior of this
    /// method is equivalent to returning all versions in the version history
    /// in order from oldest to newest.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_all_linear_versions(&self) -> Result<NamedIter<Arc<dyn VersionInterface>>, Thrown>;

    /// Returns an iterator over all the versions within this version history.
    ///
    /// If the version graph of this history is linear then the versions are
    /// returned in order of creation date, from oldest to newest. Otherwise
    /// the order of the returned versions is implementation-dependent.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_all_versions(&self) -> Result<NamedIter<Arc<dyn VersionInterface>>, Thrown>;

    /// This method returns all the frozen nodes of all the versions in this
    /// version history in the same order as `getAllLinearVersions()`.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_all_linear_frozen_nodes(&self) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;

    /// Returns an iterator over all the frozen nodes of all the versions of
    /// this version history.
    ///
    /// Under simple versioning the order of the returned nodes will be the
    /// order of their creation. Under full versioning the order is
    /// implementation-dependent.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_all_frozen_nodes(&self) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;

    /// Retrieves a particular version from this version history by version
    /// name.
    ///
    /// - `version_name`: a version name
    ///
    /// Returns a Version object.
    ///
    /// # Errors
    ///
    /// - `VersionException`: if the specified version is not in this version
    ///   history
    /// - `RepositoryException`: if an error occurs
    fn get_version(&self, version_name: &str) -> Result<Arc<dyn VersionInterface>, Thrown>;

    /// Retrieves a particular version from this version history by version
    /// label.
    ///
    /// - `label`: a version label
    ///
    /// Returns a Version object.
    ///
    /// # Errors
    ///
    /// - `VersionException`: if the specified label is not in this version
    ///   history
    /// - `RepositoryException`: if an error occurs
    fn get_version_by_label(&self, label: &str) -> Result<Arc<dyn VersionInterface>, Thrown>;

    /// Adds the specified label to the specified version.
    ///
    /// The label must be a JCR name in either qualified or extended form and
    /// therefore must conform to the syntax restriction that apply to such
    /// names. In particular a colon (:) should not be used unless it is
    /// intended as a prefix delimiter in a qualified name.
    ///
    /// Adding a version label to a version corresponds to adding a reference
    /// property with a name specified by the label parameter to the
    /// `jcr:versionLabels` sub node of the `nt:versionHistory` node. The
    /// reference property points to the `nt:version` node that represents the
    /// specified version.
    ///
    /// This is a workspace-write method and therefore the change is made
    /// immediately.
    ///
    /// Within a particular version history, a given label may appear a
    /// maximum of once. If the specified label is already assigned to a
    /// version in this history and `moveLabel` is true then the label is
    /// removed from its current location and added to the version with the
    /// specified `versionName`. If m `oveLabel` is false, then an attempt to
    /// add a label that already exists will fail.
    ///
    /// A `VersionException` is thrown if the named version is not in this
    /// `VersionHistory` or if it is the root version (`jcr:rootVersion`) or
    /// if the label specified is not a valid JCR NAME.
    ///
    /// - `version_name`: the name of the version to which the label is to be
    ///   added
    /// - `label`: the label to be added, a JCR name in either extended or
    ///   qualified form
    /// - `move_label`: if true, then if label is already assigned to a
    ///   version in this version history, it is moved to the new version
    ///   specified; if false, then attempting to assign an already used label
    ///   will throw a `LabelExistsVersionException`
    ///
    /// # Errors
    ///
    /// - `LabelExistsVersionException`: if `moveLabel` is false, and an
    ///   attempt is made to add a label that already exists in this version
    ///   history
    /// - `VersionException`: if the specified version does not exist in this
    ///   version history or if the specified version is the root version
    ///   (`jcr:rootVersion`)
    /// - `RepositoryException`: if another error occurs
    fn add_version_label(
        &self,
        version_name: &str,
        label: &str,
        move_label: bool,
    ) -> Result<(), Thrown>;

    /// Removes the specified label from among the labels of this version
    /// history.
    ///
    /// The label must be a JCR name in either qualified or extended form.
    /// This corresponds to removing a property from the `jcr:versionLabels`
    /// child node of the `nt:versionHistory` node that represents this
    /// version history.
    ///
    /// This is a workspace-write method and therefore the change is made
    /// immediately.
    ///
    /// - `label`: a version label. A JCR name in either extended or qualified
    ///   form.
    ///
    /// # Errors
    ///
    /// - `VersionException`: if the name label does not exist in this version
    ///   history
    /// - `RepositoryException`: if another error occurs
    fn remove_version_label(&self, label: &str) -> Result<(), Thrown>;

    /// Returns true if the given version has the given label.
    ///
    /// If no `$version` is given returns true if any version in the history
    /// has the given label.
    ///
    /// The label must be a JCR name in either qualified or extended form.
    ///
    /// PHPCR Note: The Java API defines this with multiple differing
    /// signatures.
    ///
    /// - `label`: a version label. A JCR name in either extended or qualified
    ///   form.
    /// - `version`: a Version object
    ///
    /// Returns a boolean.
    ///
    /// # Errors
    ///
    /// - `VersionException`: if the specified version is not of this version
    ///   history
    /// - `RepositoryException`: if another error occurs
    fn has_version_label(
        &self,
        label: &str,
        version: Option<&Arc<dyn VersionInterface>>,
    ) -> Result<bool, Thrown>;

    /// Returns all version labels of the given version - empty array if none.
    ///
    /// If a `$version` is given returns all version labels of the history or
    /// an empty array if there are none.
    ///
    /// Note: The Java API defines this with multiple differing signatures.
    ///
    /// - `version`: a Version object
    ///
    /// Returns all the labels of the (given) version (history).
    ///
    /// # Errors
    ///
    /// - `VersionException`: if the specified version is not in this version
    ///   history
    /// - `RepositoryException`: if another error occurs
    fn get_version_labels(
        &self,
        version: Option<&Arc<dyn VersionInterface>>,
    ) -> Result<Vec<String>, Thrown>;

    /// Removes the named version from this version history and automatically
    /// repairs the version graph.
    ///
    /// If the version to be removed is V, V's predecessor set is P and V's
    /// successor set is S, then the version graph is repaired s follows:
    ///
    /// - For each member of P, remove the reference to V from its successor
    ///   list and add references to each member of S.
    /// - For each member of S, remove the reference to V from its predecessor
    ///   list and add references to each member of P.
    ///
    /// Note that this change is made immediately; there is no need to call
    /// save. In fact, since the the version storage is read-only with respect
    /// to normal repository methods, save does not even function in this
    /// context.
    ///
    /// - `version_name`: the name of a version in this version history
    ///
    /// # Errors
    ///
    /// - `ReferentialIntegrityException`: if the specified version is
    ///   currently the target of a REFERENCE property elsewhere in the
    ///   repository (not necessarily in this workspace) and the current
    ///   Session has read access to that REFERENCE property
    /// - `AccessDeniedException`: if the current Session does not have
    ///   permission to remove the specified version or if the specified
    ///   version is currently the target of a REFERENCE property elsewhere in
    ///   the repository (not just in this workspace) and the current Session
    ///   does not have read access to that REFERENCE property
    /// - `UnsupportedRepositoryOperationException`: if this operation is not
    ///   supported by the implementation
    /// - `VersionException`: if the named version is not in this version
    ///   history
    /// - `RepositoryException`: if another error occurs
    fn remove_version(&self, version_name: &str) -> Result<(), Thrown>;
}
