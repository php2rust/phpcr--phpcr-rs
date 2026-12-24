//! `PHPCR\NodeType\NodeTypeInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NodeTypeInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::iter::NamedIter;
use crate::node_type::{
    NodeDefinitionInterface, NodeTypeDefinitionInterface, PropertyDefinitionInterface,
};

/// A constant for the node type name `nt:base` (in extended form).
///
/// Constants for the names of the properties declared by `nt:base` are:
///
/// - `PropertyInterface::JCR_PRIMARY_TYPE`
/// - `PropertyInterface::JCR_MIXIN_TYPES`
pub const NT_BASE: &str = "{http://www.jcp.org/jcr/nt/1.0}base";

/// A constant for the node type name `nt:hierarchyNode` (in extended form).
pub const NT_HIERARCHY_NODE: &str = "{http://www.jcp.org/jcr/nt/1.0}hierarchyNode";

/// A constant for the node type name `nt:folder` (in extended form).
pub const NT_FOLDER: &str = "{http://www.jcp.org/jcr/nt/1.0}folder";

/// A constant for the node type name `nt:file` (in extended form).
///
/// A constant for the name of the child node declared by `nt:file` is:
/// `NodeInterface::JCR_CONTENT`.
pub const NT_FILE: &str = "{http://www.jcp.org/jcr/nt/1.0}file";

/// A constant for the node type name `nt:linkedFile` (in extended form).
///
/// A constant for the name of the property declared by `nt:linkedFile` is:
/// `PropertyInterface::JCR_CONTENT`.
pub const NT_LINKED_FILE: &str = "{http://www.jcp.org/jcr/nt/1.0}linkedFile";

/// A constant for the node type name `nt:resource` (in extended form).
///
/// A constant for the name of the property declared by `nt:resource` is:
/// `PropertyInterface::JCR_DATA`.
pub const NT_RESOURCE: &str = "{http://www.jcp.org/jcr/nt/1.0}resource";

/// A constant for the node type name `nt:unstructured` (in extended form).
pub const NT_UNSTRUCTURED: &str = "{http://www.jcp.org/jcr/nt/1.0}unstructured";

/// A constant for the node type name `nt:address` (in extended form).
///
/// Constants for the names of the properties declared by `nt:base` are:
///
/// - `PropertyInterface::JCR_PROTOCOL`
/// - `PropertyInterface::JCR_HOST`
/// - `PropertyInterface::JCR_PORT`
/// - `PropertyInterface::JCR_REPOSITORY`
/// - `PropertyInterface::JCR_WORKSPACE`
/// - `PropertyInterface::JCR_PATH`
/// - `PropertyInterface::JCR_ID`
pub const NT_ADDRESS: &str = "{http://www.jcp.org/jcr/nt/1.0}address";

/// A constant for the node type name `mix:referenceable` (in extended form).
///
/// A constant for the name of the property declared by `mix:referenceable`
/// is: `PropertyInterface::JCR_UUID`.
pub const MIX_REFERENCEABLE: &str = "{http://www.jcp.org/jcr/mix/1.0}referenceable";

/// A constant for the node type name `mix:title` (in extended form).
///
/// Constants for the names of the properties declared by `mix:title` are:
///
/// - `PropertyInterface::JCR_TITLE`
/// - `PropertyInterface::JCR_DESCRIPTION`
pub const MIX_TITLE: &str = "{http://www.jcp.org/jcr/mix/1.0}title";

/// A constant for the node type name `mix:created` (in extended form).
///
/// Constants for the names of the properties declared by `mix:created` are:
///
/// - `PropertyInterface::JCR_CREATED`
/// - `PropertyInterface::JCR_CREATED_BY`
pub const MIX_CREATED: &str = "{http://www.jcp.org/jcr/mix/1.0}created";

/// A constant for the node type name `mix:lastModified` (in extended form).
///
/// Constants for the names of the properties declared by `mix:lastModified`
/// are:
///
/// - `PropertyInterface::JCR_LAST_MODIFIED`
/// - `PropertyInterface::JCR_LAST_MODIFIED_BY`
pub const MIX_LAST_MODIFIED: &str = "{http://www.jcp.org/jcr/mix/1.0}lastModified";

/// A constant for the node type name `mix:language` (in extended form).
///
/// A constant for the name of the property declared by `mix:language` is:
/// `PropertyInterface::JCR_LANGUAGE`.
pub const MIX_LANGUAGE: &str = "{http://www.jcp.org/jcr/mix/1.0}language";

/// A constant for the node type name `mix:mimeType` (in extended form).
///
/// Constants for the names of the properties declared by `mix:mimeType` are:
///
/// - `PropertyInterface::JCR_MIMETYPE`
/// - `PropertyInterface::JCR_ENCODING`
pub const MIX_MIMETYPE: &str = "{http://www.jcp.org/jcr/mix/1.0}mimeType";

/// A constant for the node type name `nt:nodeType` (in extended form).
///
/// Constants for the names of the child items declared by `nt:nodeType` are:
///
/// - `PropertyInterface::JCR_NODE_TYPE_NAME`
/// - `PropertyInterface::JCR_SUPERTYPES`
/// - `PropertyInterface::JCR_IS_ABSTRACT`
/// - `PropertyInterface::JCR_IS_MIXIN`
/// - `PropertyInterface::JCR_HAS_ORDERABLE_CHILD_NODES`
/// - `PropertyInterface::JCR_PRIMARY_ITEM_NAME`
/// - `NodeInterface::JCR_PROPERTY_DEFINITION`
/// - `NodeInterface::JCR_CHILD_NODE_DEFINITION`
pub const NT_NODE_TYPE: &str = "{http://www.jcp.org/jcr/nt/1.0}nodeType";

/// A constant for the node type name `nt:propertyDefinition` (in extended
/// form).
///
/// Constants for the names of the properties declared by
/// `nt:propertyDefinition` are:
///
/// - `PropertyInterface::JCR_NAME`
/// - `PropertyInterface::JCR_AUTOCREATED`
/// - `PropertyInterface::JCR_MANDATORY`
/// - `PropertyInterface::JCR_PROTECTED`
/// - `PropertyInterface::JCR_ON_PARENT_VERSION`
/// - `PropertyInterface::JCR_REQUIRED_TYPE`
/// - `PropertyInterface::JCR_VALUE_CONSTRAINTS`
/// - `PropertyInterface::JCR_DEFAULT_VALUES`
/// - `PropertyInterface::JCR_MULTIPLE`
pub const NT_PROPERTY_DEFINITION: &str = "{http://www.jcp.org/jcr/nt/1.0}propertyDefinition";

/// A constant for the node type name `nt:childNodeDefinition` (in extended
/// form).
///
/// Constants for the names of the properties declared by
/// `nt:childNodeDefinition` are:
///
/// - `PropertyInterface::JCR_NAME`
/// - `PropertyInterface::JCR_AUTOCREATED`
/// - `PropertyInterface::JCR_MANDATORY`
/// - `PropertyInterface::JCR_PROTECTED`
/// - `PropertyInterface::JCR_ON_PARENT_VERSION`
/// - `PropertyInterface::JCR_REQUIRED_PRIMARY_TYPES`
/// - `PropertyInterface::JCR_DEFAULT_PRIMARY_TYPE`
/// - `PropertyInterface::JCR_SAME_NAME_SIBLINGS`
pub const NT_CHILD_NODE_DEFINITION: &str = "{http://www.jcp.org/jcr/nt/1.0}childNodeDefinition";

/// A constant for the node type name `mix:shareable` (in extended form).
pub const MIX_SHAREABLE: &str = "{http://www.jcp.org/jcr/mix/1.0}shareable";

/// A constant for the node type name `mix:lockable` (in extended form).
///
/// Constants for the names of the properties declared by `mix:lockable` are:
///
/// - `PropertyInterface::JCR_LOCK_OWNER`
/// - `PropertyInterface::JCR_LOCK_IS_DEEP`
pub const MIX_LOCKABLE: &str = "{http://www.jcp.org/jcr/mix/1.0}lockable";

/// A constant for the node type name `mix:lifecycle` (in extended form).
///
/// Constants for the names of the properties declared by `mix:lifecycle` are:
///
/// - `PropertyInterface::JCR_LIFECYCLE_POLICY`
/// - `PropertyInterface::JCR_CURRENT_LIFECYCLE_STATE`
pub const MIX_LIFECYCLE: &str = "{http://www.jcp.org/jcr/mix/1.0}lifecycle";

/// A constant for the node type name `mix:simpleVersionable` (in extended
/// form).
///
/// A constant for the name of the property declared by
/// `mix:simpleVersionable` is: `PropertyInterface::JCR_IS_CHECKED_OUT`.
pub const MIX_SIMPLE_VERSIONABLE: &str = "{http://www.jcp.org/jcr/mix/1.0}simpleVersionable";

/// A constant for the node type name `mix:versionable` (in extended form).
///
/// Constants for the names of the properties declared by `mix:versionable`
/// are:
///
/// - `PropertyInterface::JCR_VERSION_HISTORY`
/// - `PropertyInterface::JCR_BASE_VERSION`
/// - `PropertyInterface::JCR_PREDECESSORS`
/// - `PropertyInterface::JCR_MERGE_FAILED`
/// - `PropertyInterface::JCR_ACTIVITY`
/// - `PropertyInterface::JCR_CONFIGURATION`
pub const MIX_VERSIONABLE: &str = "{http://www.jcp.org/jcr/mix/1.0}versionable";

/// A constant for the node type name `nt:versionHistory` (in extended form).
///
/// Constants for the names of the child items declared by `nt:versionHistory`
/// are:
///
/// - `PropertyInterface::JCR_VERSIONABLE_UUID`
/// - `PropertyInterface::JCR_COPIED_FROM`
/// - `NodeInterface::JCR_ROOT_VERSION`
/// - `NodeInterface::JCR_VERSION_LABELS`
pub const NT_VERSION_HISTORY: &str = "{http://www.jcp.org/jcr/nt/1.0}versionHistory";

/// A constant for the node type name `nt:version` (in extended form).
///
/// Constants for the names of the child items declared by `nt:version` are:
///
/// - `PropertyInterface::JCR_CREATED`
/// - `PropertyInterface::JCR_PREDECESSORS`
/// - `PropertyInterface::JCR_SUCCESSORS`
/// - `PropertyInterface::JCR_ACTIVITY`
/// - `NodeInterface::JCR_FROZEN_NODE`
pub const NT_VERSION: &str = "{http://www.jcp.org/jcr/nt/1.0}version";

/// A constant for the node type name `nt:frozenNode` (in extended form).
///
/// Constants for the names of the properties declared by `nt:frozenNode` are:
///
/// - `PropertyInterface::JCR_FROZEN_PRIMARY_TYPE`
/// - `PropertyInterface::JCR_FROZEN_MIXIN_TYPES`
/// - `PropertyInterface::JCR_FROZEN_UUID`
pub const NT_FROZEN_NODE: &str = "{http://www.jcp.org/jcr/nt/1.0}frozenNode";

/// A constant for the node type name `nt:versionedChild` (in extended form).
///
/// A constant for the name of the property declared by `nt:versionedChild`
/// is: `PropertyInterface::JCR_CHILD_VERSION_HISTORY`.
pub const NT_VERSIONED_CHILD: &str = "{http://www.jcp.org/jcr/nt/1.0}versionedChild";

/// A constant for the node type name `nt:activity` (in extended form).
///
/// A constant for the name of the property declared by `nt:activity` is:
/// `PropertyInterface::JCR_TITLE`.
pub const NT_ACTIVITY: &str = "{http://www.jcp.org/jcr/nt/1.0}activity";

/// A constant for the node type name `nt:configuration` (in extended form).
///
/// A constant for the name of the property declared by `nt:configuration` is:
/// `PropertyInterface::JCR_ROOT`.
pub const NT_CONFIGURATION: &str = "{http://www.jcp.org/jcr/nt/1.0}configuration";

/// A constant for the node type name `nt:query` (in extended form).
///
/// Constants for the names of the properties declared by `nt:query` are:
///
/// - `PropertyInterface::JCR_STATEMENT`
/// - `PropertyInterface::JCR_LANGUAGE`
pub const NT_QUERY: &str = "{http://www.jcp.org/jcr/nt/1.0}query";

/// A `NodeType` object represents a "live" node type that is registered in
/// the repository.
pub trait NodeTypeInterface: NodeTypeDefinitionInterface {
    /// Returns all supertypes of this node type in the node type inheritance
    /// hierarchy.
    ///
    /// For primary types apart from `nt:base`, this list will always include
    /// at least `nt:base`. For mixin types, there is no required supertype.
    ///
    /// Returns all parent `NodeTypes`.
    fn get_supertypes(&self) -> Result<Vec<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns the names of all supertypes of this node type in the node type
    /// inheritance hierarchy.
    ///
    /// For primary types apart from `nt:base`, this list will always include
    /// at least `nt:base`. For mixin types, there is no required supertype.
    fn get_supertype_names(&self) -> Result<Vec<String>, Thrown>;

    /// Returns the direct supertypes of this node type in the node type
    /// inheritance hierarchy, that is, those actually declared in this node
    /// type.
    ///
    /// In single-inheritance systems, this will always be an array of size 0
    /// or 1. In systems that support multiple inheritance of node types this
    /// array may be of size greater than 1.
    ///
    /// Returns the direct parents of this type.
    fn get_declared_supertypes(&self) -> Result<Vec<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns all subtypes of this node type in the node type inheritance
    /// hierarchy.
    fn get_subtypes(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns the direct subtypes of this node type in the node type
    /// inheritance hierarchy, that is, those which actually declared this
    /// node type in their list of supertypes.
    fn get_declared_subtypes(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Reports if the name of this node type or any of its direct or indirect
    /// supertypes is equal to `nodeTypeName`.
    ///
    /// Returns true if the name of this node type or any of its direct or
    /// indirect supertypes is equal to `nodeTypeName`, otherwise returns
    /// false.
    ///
    /// - `node_type_name`: the name of a node type
    fn is_node_type(&self, node_type_name: &str) -> Result<bool, Thrown>;

    /// Returns an array containing the property definitions of this node
    /// type.
    ///
    /// This includes both those property definitions actually declared in
    /// this node type and those inherited from the supertypes of this type.
    fn get_property_definitions(&self)
    -> Result<Vec<Arc<dyn PropertyDefinitionInterface>>, Thrown>;

    /// Returns an array containing the child node definitions of this node
    /// type.
    ///
    /// This includes both those child node definitions actually declared in
    /// this node type and those inherited from the supertypes of this node
    /// type.
    fn get_child_node_definitions(&self) -> Result<Vec<Arc<dyn NodeDefinitionInterface>>, Thrown>;

    /// Determines if the node type allows to set the value of a property.
    ///
    /// Returns true if setting `propertyName` is allowed and the value is of
    /// the required type or can be converted into that type. Otherwise
    /// returns false.
    ///
    /// - `property_name`: The name of the property
    /// - `value`: A value or an array of values
    ///
    /// Returns true if setting `propertyName` to value is allowed by this
    /// node type, else false.
    fn can_set_property(&self, property_name: &str, value: &Value) -> Result<bool, Thrown>;

    /// Determines if this node type allows the addition of a child node.
    ///
    /// Returns true if this node type allows the addition of a child node
    /// called `childNodeName` without specific node type information (that
    /// is, given the definition of this parent node type, the child node name
    /// is sufficient to determine the intended child node type). Returns
    /// false otherwise. If `$nodeTypeName` is given returns true if this node
    /// type allows the addition of a child node called `childNodeName` of
    /// node type `nodeTypeName`. Returns false otherwise.
    ///
    /// - `child_node_name`: the name of the child node
    /// - `node_type_name`: the name of the node type of the child node
    ///
    /// Returns true, if the node type allows the addition of a child node,
    /// else false.
    fn can_add_child_node(
        &self,
        child_node_name: &str,
        node_type_name: Option<&str>,
    ) -> Result<bool, Thrown>;

    /// Reports if the node type allows the removal of the given node.
    ///
    /// Returns true if removing the child node called `nodeName` is allowed
    /// by this node type. Returns false otherwise.
    ///
    /// - `node_name`: the name of the child node
    ///
    /// Returns true, if the node type allows to remove the passed node, else
    /// false.
    fn can_remove_node(&self, node_name: &str) -> Result<bool, Thrown>;

    /// Determines if the node type allows to remove the property identified
    /// by the given name.
    ///
    /// Returns true if removing the property called `propertyName` is allowed
    /// by this node type. Returns false otherwise.
    ///
    /// - `property_name`: The name of the property
    ///
    /// Returns true, if the removal of the property is allowed, else false.
    fn can_remove_property(&self, property_name: &str) -> Result<bool, Thrown>;
}
