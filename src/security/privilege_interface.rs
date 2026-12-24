//! `PHPCR\Security\PrivilegeInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Security/PrivilegeInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

/// A constant representing `jcr:read` (in extended form), the privilege to
/// retrieve a node and get its properties and their values.
pub const JCR_READ: &str = "{http://www.jcp.org/jcr/1.0}read";

/// A constant representing `jcr:modifyProperties` (in extended form), the
/// privilege to create, modify and remove the properties of a node.
pub const JCR_MODIFY_PROPERTIES: &str = "{http://www.jcp.org/jcr/1.0}modifyProperties";

/// A constant representing `jcr:addChildNodes` (in extended form), the
/// privilege to create child nodes of a node.
pub const JCR_ADD_CHILD_NODES: &str = "{http://www.jcp.org/jcr/1.0}addChildNodes";

/// A constant representing `jcr:removeNode` (in extended form), the privilege
/// to remove a node.
///
/// In order to actually remove a node requires `jcr:removeNode` on that node
/// and `jcr:removeChildNodes` on the parent node.
///
/// The distinction is provided in order to reflect implementations that
/// internally model "remove" as a "delete" instead of a "unlink". A
/// repository that uses the "delete" model can have `jcr:removeChildNodes` in
/// every access control policy, so that removal is effectively controlled by
/// `jcr:removeNode`.
pub const JCR_REMOVE_NODE: &str = "{http://www.jcp.org/jcr/1.0}removeNode";

/// A constant representing `jcr:removeChildNodes` (in extended form), the
/// privilege to remove child nodes of a node.
///
/// In order to actually remove a node requires `jcr:removeNode` on that node
/// and `jcr:removeChildNodes` on the parent node.
///
/// The distinction is provided in order to reflect implementations that
/// internally model "remove" as a "unlink" instead of a "delete". A
/// repository that uses the "unlink" model can have `jcr:removeNode` in every
/// access control policy, so that removal is effectively controlled by
/// `jcr:removeChildNodes`.
pub const JCR_REMOVE_CHILD_NODES: &str = "{http://www.jcp.org/jcr/1.0}removeChildNodes";

/// A constant representing `jcr:write` (in extended form), an aggregate
/// privilege that contains:
///
/// - `jcr:modifyProperties`
/// - `jcr:addChildNodes`
/// - `jcr:removeNode`
/// - `jcr:removeChildNodes`
pub const JCR_WRITE: &str = "{http://www.jcp.org/jcr/1.0}write";

/// A constant representing `jcr:readAccessControl` (in extended form), the
/// privilege to get the access control policy of a node.
pub const JCR_READ_ACCESS_CONTROL: &str = "{http://www.jcp.org/jcr/1.0}readAccessControl";

/// A constant representing `jcr:modifyAccessControl` (in extended form), the
/// privilege to modify the access control policies of a node.
pub const JCR_MODIFY_ACCESS_CONTROL: &str = "{http://www.jcp.org/jcr/1.0}modifyAccessControl";

/// A constant representing `jcr:lockManagement` (in extended form), the
/// privilege to lock and unlock a node.
pub const JCR_LOCK_MANAGEMENT: &str = "{http://www.jcp.org/jcr/1.0}lockManagement";

/// A constant representing `jcr:versionManagement` (in extended form), the
/// privilege to perform versioning operations on a node.
pub const JCR_VERSION_MANAGEMENT: &str = "{http://www.jcp.org/jcr/1.0}versionManagement";

/// A constant representing `jcr:nodeTypeManagement` (in extended form), the
/// privilege to add and remove mixin node types and change the primary node
/// type of a node.
pub const JCR_NODE_TYPE_MANAGEMENT: &str = "{http://www.jcp.org/jcr/1.0}nodeTypeManagement";

/// A constant representing `jcr:retentionManagement` (in extended form), the
/// privilege to perform retention management operations on a node.
pub const JCR_RETENTION_MANAGEMENT: &str = "{http://www.jcp.org/jcr/1.0}retentionManagement";

/// A constant representing `jcr:lifecycleManagement` (in extended form), the
/// privilege to perform lifecycle operations on a node.
pub const JCR_LIFECYCLE_MANAGEMENT: &str = "{http://www.jcp.org/jcr/1.0}lifecycleManagement";

/// A constant representing `jcr:workspaceManagement` (in expanded form), the
/// privilege to create and remove workspaces in the repository.
pub const JCR_WORKSPACE_MANAGEMENT: &str = "{http://www.jcp.org/jcr/1.0}workspaceManagement";

/// A constant representing `jcr:nodeTypeDefinitionManagement` (in expanded
/// form), the privilege to register, unregister and change the definitions of
/// node type in the repository.
pub const JCR_NODE_TYPE_DEFINITION_MANAGEMENT: &str =
    "{http://www.jcp.org/jcr/1.0}nodeTypeDefinitionManagement";

/// A constant representing `jcr:namespaceManagement` (in expanded form), the
/// privilege to register, unregister and modify namespace definitions.
pub const JCR_NAMESPACE_MANAGEMENT: &str = "{http://www.jcp.org/jcr/1.0}namespaceManagement";

/// A constant representing `jcr:all` (in extended form), an aggregate
/// privilege that contains all predefined privileges.
///
/// - `jcr:read`
/// - `jcr:write`
/// - `jcr:readAccessControl`
/// - `jcr:modifyAccessControl`
/// - `jcr:lockManagement`
/// - `jcr:versionManagement`
/// - `jcr:nodeTypeManagement`
/// - `jcr:retentionManagement`
/// - `jcr:lifecycleManagement`
/// - `jcr:workspaceManagement`
/// - `jcr:nodeTypeDefinitionManagement`
/// - `jcr:namespaceManagement`
///
/// It should, in addition, include all implementation-defined privileges.
pub const JCR_ALL: &str = "{http://www.jcp.org/jcr/1.0}all";

/// A privilege represents the capability of performing a particular set of
/// operations on items in the JCR repository.
///
/// Each privilege is identified by a JCR name. JCR defines a set of standard
/// privileges in the jcr namespace. Implementations may add additional
/// privileges in namespaces other than jcr.
///
/// A privilege may be an aggregate privilege. Aggregate privileges are sets
/// of other privileges. Granting, denying, or testing an aggregate privilege
/// is equivalent to individually granting, denying, or testing each privilege
/// it contains. The privileges contained by an aggregate privilege may
/// themselves be aggregate privileges if the resulting privilege graph is
/// acyclic.
///
/// A privilege may be an abstract privilege. Abstract privileges cannot
/// themselves be granted or denied, but can be composed into aggregate
/// privileges which are granted or denied.
///
/// A privilege can be both aggregate and abstract.
pub trait PrivilegeInterface: Any + fmt::Debug + Send + Sync {
    /// Returns the name of this privilege.
    ///
    /// Returns the name of this privilege.
    fn get_name(&self) -> Result<String, Thrown>;

    /// Returns whether this privilege is an abstract privilege.
    ///
    /// Returns true if this privilege is an abstract privilege; false
    /// otherwise.
    fn is_abstract(&self) -> Result<bool, Thrown>;

    /// Returns whether this privilege is an aggregate privilege.
    ///
    /// Returns true if this privilege is an aggregate privilege; false
    /// otherwise.
    fn is_aggregate(&self) -> Result<bool, Thrown>;

    /// If this privilege is an aggregate privilege, returns the privileges
    /// directly contained by the aggregate privilege.
    ///
    /// Otherwise returns an empty array.
    fn get_declared_aggregate_privileges(&self)
    -> Result<Vec<Arc<dyn PrivilegeInterface>>, Thrown>;

    /// If this privilege is an aggregate privilege, returns the privileges it
    /// contains, the privileges contained by any aggregate privileges among
    /// those, and so on (the transitive closure of privileges contained by
    /// this privilege).
    ///
    /// Otherwise returns an empty array.
    fn get_aggregate_privileges(&self) -> Result<Vec<Arc<dyn PrivilegeInterface>>, Thrown>;
}
