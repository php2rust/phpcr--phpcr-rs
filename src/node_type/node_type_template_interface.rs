//! `PHPCR\NodeType\NodeTypeTemplateInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NodeTypeTemplateInterface.php

use crate::node_type::templates::Templates;
use crate::node_type::{
    NodeDefinitionInterface, NodeTypeDefinitionInterface, PropertyDefinitionInterface,
};

/// The `NodeTypeTemplate` interface represents a simple container structure
/// used to define node types which are then registered through the
/// `NodeTypeManagerInterface::registerNodeType()` method.
///
/// `NodeTypeTemplateInterface`, like `NodeTypeInterface`, is a subclass of
/// `NodeTypeDefinitionInterface` so it shares with `NodeTypeInterface` those
/// methods that are relevant to a static definition. In addition,
/// `NodeTypeTemplate` provides methods for setting the attributes of the
/// definition. Implementations of this interface need not contain any
/// validation logic.
///
/// See the corresponding get methods for each attribute in
/// `NodeTypeDefinitionInterface` for the default values assumed when a new
/// empty `NodeTypeTemplateInterface` is created (as opposed to one extracted
/// from an existing `NodeTypeInterface`).
pub trait NodeTypeTemplateInterface: NodeTypeDefinitionInterface {
    /// Sets the name of the node type.
    ///
    /// - `name`: the name of the node type to be set
    fn set_name(&self, name: &str);

    /// Sets the names of the supertypes of the node type.
    ///
    /// - `names`: the names of the node supertypes to be set
    fn set_declared_super_type_names(&self, names: &[String]);

    /// Sets the abstract flag of the node type.
    ///
    /// - `abstract_status`: whether this type is abstract
    fn set_abstract(&self, abstract_status: bool);

    /// Sets the mixin flag of the node type.
    ///
    /// - `mixin`: whether this type is a mixin type (or a primary type)
    fn set_mixin(&self, mixin: bool);

    /// Sets the orderable child nodes flag of the node type.
    ///
    /// - `orderable`: Whether nodes of this type can have orderable children
    fn set_orderable_child_nodes(&self, orderable: bool);

    /// Sets the name of the primary item.
    ///
    /// - `name`: the name of the primary item
    fn set_primary_item_name(&self, name: &str);

    /// Sets the queryable status of the node type.
    ///
    /// - `queryable`: whether this node is queryable
    fn set_queryable(&self, queryable: bool);

    /// Returns a mutable List of `PropertyDefinitionTemplate` objects.
    ///
    /// To define a new `NodeTypeTemplate` or change an existing one,
    /// `PropertyDefinitionTemplate` objects can be added to or removed from
    /// this list.
    ///
    /// Returns A mutable List (implementing `\Traversable`, `\ArrayAccess`,
    /// and `\Countable`) of `PropertyDefinitionTemplate` objects.
    fn get_property_definition_templates(&self) -> Templates<dyn PropertyDefinitionInterface>;

    /// Returns a mutable List of `NodeDefinitionTemplate` objects.
    ///
    /// To define a new `NodeTypeTemplate` or change an existing one,
    /// `NodeDefinitionTemplate` objects can be added to or removed from this
    /// list.
    ///
    /// Returns A mutable List (implementing `\Traversable`, `\ArrayAccess`,
    /// and `\Countable`) of `NodeDefinitionTemplate` objects.
    fn get_node_definition_templates(&self) -> Templates<dyn NodeDefinitionInterface>;
}
