//! `PHPCR\NodeType\NodeTypeDefinitionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NodeTypeDefinitionInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use crate::node_type::{NodeDefinitionInterface, PropertyDefinitionInterface};

/// The `NodeTypeDefinition` interface provides methods for discovering the
/// static definition of a node type.
///
/// The information methods may be used both before and after the node type is
/// registered. Its subclass `NodeType` adds methods that are relevant only
/// when the node type is "live"; that is, after it has been registered. Note
/// that the separate `NodeDefinition` interface only plays a significant role
/// in implementations that support node type registration.
///
/// In those cases it serves as the superclass of both `NodeType` and
/// `NodeTypeTemplate`. In implementations that do not support node type
/// registration, only objects implementing the subinterface `NodeType` will
/// be encountered.
pub trait NodeTypeDefinitionInterface: Any + fmt::Debug + Send + Sync {
    /// Returns the name of the node type.
    ///
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinition` object is actually a newly-created empty
    /// `NodeTypeTemplate`, then this method will return null.
    ///
    /// Returns the name of the node type.
    fn get_name(&self) -> Option<String>;

    /// Returns the names of the supertypes actually declared in this node
    /// type.
    ///
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinition` object is actually a newly-created empty
    /// `NodeTypeTemplate`, then this method will return an array containing a
    /// single string indicating the node type `nt:base`.
    fn get_declared_supertype_names(&self) -> Vec<String>;

    /// Reports if this is an abstract node type.
    ///
    /// Returns true if this is an abstract node type; returns false
    /// otherwise. An abstract node type is one that cannot be assigned as the
    /// primary or mixin type of a node but can be used in the definitions of
    /// other node types as a superclass.
    ///
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinition` object is actually a newly-created empty
    /// `NodeTypeTemplate`, then this method will return false.
    ///
    /// Returns true, if the current type is abstract, else false.
    fn is_abstract(&self) -> bool;

    /// Reports if this is a mixin node type.
    ///
    /// Returns true if this is a mixin type; returns false if it is primary.
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinition` object is actually a newly-created empty
    /// `NodeTypeTemplate`, then this method will return false.
    ///
    /// Returns True if this is a mixin type, else false;.
    fn is_mixin(&self) -> bool;

    /// Determines if nodes of this type must support orderable child nodes.
    ///
    /// Returns true if nodes of this type must support orderable child nodes;
    /// returns false otherwise. If a node type returns true on a call to this
    /// method, then all nodes of that node type must support the method
    /// `NodeInterface::orderBefore()`. If a node type returns false on a call
    /// to this method, then nodes of that node type may support
    /// `NodeInterface::orderBefore()`. Only the primary node type of a node
    /// controls that node's status in this regard. This setting on a mixin
    /// node type will not have any effect on the node.
    ///
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinitionInterface` object is actually a newly-created empty
    /// `NodeTypeTemplateInterface`, then this method will return false.
    ///
    /// Returns true, if nodes of this type must support orderable child
    /// nodes, else false.
    fn has_orderable_child_nodes(&self) -> bool;

    /// Determines if the node type is queryable.
    ///
    /// Returns true if the node type is queryable, meaning that the
    /// available-query-operators, full-text-searchable and query-orderable
    /// attributes of its property definitions take effect.
    ///
    /// If a node type is declared non-queryable then these attributes of its
    /// property definitions have no effect.
    ///
    /// Returns true, if the node type is queryable, else false.
    fn is_queryable(&self) -> bool;

    /// Returns the name of the primary item (one of the child items of the
    /// nodes of this node type).
    ///
    /// If this node has no primary item, then this method returns null. This
    /// indicator is used by the method `NodeInterface::getPrimaryItem()`.
    ///
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinitionInterface` object is actually a newly-created empty
    /// `NodeTypeTemplateInterface`, then this method will return null.
    ///
    /// Returns the name of the primary item.
    fn get_primary_item_name(&self) -> Option<String>;

    /// The property definitions declared directly in this node type.
    ///
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinition` object is actually a newly-created empty
    /// `NodeTypeTemplate`, then this method will return null.
    fn get_declared_property_definitions(
        &self,
    ) -> Option<Vec<Arc<dyn PropertyDefinitionInterface>>>;

    /// The child node definitions declared directly in this node type.
    ///
    /// In implementations that support node type registration, if this
    /// `NodeTypeDefinition` object is actually a newly-created empty
    /// `NodeTypeTemplate`, then this method will return null.
    fn get_declared_child_node_definitions(&self) -> Option<Vec<Arc<dyn NodeDefinitionInterface>>>;
}
