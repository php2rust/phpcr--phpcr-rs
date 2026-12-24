//! `PHPCR\NodeType\NodeTypeManagerInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NodeTypeManagerInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::iter::NamedIter;
use crate::node_type::{
    NodeDefinitionTemplateInterface, NodeTypeDefinitionInterface, NodeTypeInterface,
    NodeTypeTemplateInterface, PropertyDefinitionTemplateInterface,
};

/// Allows for the retrieval and (in implementations that support it) the
/// registration of node types.
///
/// Accessed via `WorkspaceInterface::getNodeTypeManager()`.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. `NodeTypeManager` has to implement either `\RecursiveIterator` or
/// `\Iterator`. The iterator is equivalent to `getAllNodeTypes()` returning a
/// list of all node types. The iterator keys are the node type names.
pub trait NodeTypeManagerInterface: Any + fmt::Debug + Send + Sync {
    /// Returns the named node type.
    ///
    /// - `node_type_name`: the name of an existing node type
    ///
    /// Returns a `NodeType` object.
    ///
    /// # Errors
    ///
    /// - `NoSuchNodeTypeException`: if no node type of the given name exists
    /// - `RepositoryException`: if another error occurs
    fn get_node_type(&self, node_type_name: &str) -> Result<Arc<dyn NodeTypeInterface>, Thrown>;

    /// Determines if the given node type is registered.
    ///
    /// Returns true if a node type with the specified name is registered.
    /// Returns false otherwise.
    ///
    /// - `name`: the name of node type
    ///
    /// Returns true, if the node type identified by its name is registered,
    /// else false.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn has_node_type(&self, name: &str) -> Result<bool, Thrown>;

    /// Returns an iterator over all available node types (primary and mixin).
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_all_node_types(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns an iterator over all available primary node types.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_primary_node_types(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns an iterator over all available mixin node types.
    ///
    /// If none are available, an empty iterator is returned.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_mixin_node_types(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns an empty `NodeTypeTemplateInterface` which can then be used to
    /// define a node type and passed to
    /// `NodeTypeManagerInterface::registerNodeType()`.
    ///
    /// If `$ntd` is given: Returns a `NodeTypeTemplateInterface` holding the
    /// specified node type definition. This template can then be altered and
    /// passed to `NodeTypeManagerInterface::registerNodeType()`.
    ///
    /// - `ntd`: a `NodeTypeDefinition`
    ///
    /// Returns a `NodeTypeTemplate`.
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `RepositoryException`: if another error occurs
    fn create_node_type_template(
        &self,
        ntd: Option<&Arc<dyn NodeTypeDefinitionInterface>>,
    ) -> Result<Arc<dyn NodeTypeTemplateInterface>, Thrown>;

    /// Returns an empty `NodeDefinitionTemplate` which can then be used to
    /// create a child node definition and attached to a `NodeTypeTemplate`.
    ///
    /// Returns a `NodeDefinitionTemplate`.
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `RepositoryException`: if another error occurs
    fn create_node_definition_template(
        &self,
    ) -> Result<Arc<dyn NodeDefinitionTemplateInterface>, Thrown>;

    /// Returns an empty `PropertyDefinitionTemplateInterface` which can then
    /// be used to create a property definition and attached to a
    /// `NodeTypeTemplateInterface`.
    ///
    /// Returns an empty `PropertyDefinitionTemplateInterface` instance.
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `RepositoryException`: if another error occurs
    fn create_property_definition_template(
        &self,
    ) -> Result<Arc<dyn PropertyDefinitionTemplateInterface>, Thrown>;

    /// Registers a new node type or updates an existing node type using the
    /// specified definition and returns the resulting `NodeTypeInterface`
    /// object.
    ///
    /// Typically, the object passed to this method will be a
    /// `NodeTypeTemplateInterface` (a subclass of
    /// `NodeTypeDefinitionInterface`) acquired from
    /// `NodeTypeManagerInterface::createNodeTypeTemplate()` and then
    /// filled-in with definition information.
    ///
    /// - `ntd`: a `NodeTypeDefinitionInterface` instance
    /// - `allow_update`: whether to fail if node already exists or to update
    ///   it
    ///
    /// Returns the registered node type.
    ///
    /// # Errors
    ///
    /// - `InvalidNodeTypeDefinitionException`: if the
    ///   `NodeTypeDefinitionInterface` is invalid
    /// - `NodeTypeExistsException`: if `allowUpdate` is false and the
    ///   `NodeTypeDefinition` specifies a node type name that is already
    ///   registered
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `RepositoryException`: if another error occurs
    fn register_node_type(
        &self,
        ntd: &Arc<dyn NodeTypeDefinitionInterface>,
        allow_update: bool,
    ) -> Result<Arc<dyn NodeTypeInterface>, Thrown>;

    /// Registers or updates the specified array of `NodeTypeDefinition`
    /// objects.
    ///
    /// This method is used to register or update a set of node types with
    /// mutual dependencies. Returns an iterator over the resulting `NodeType`
    /// objects. The effect of the method is "all or nothing"; if an error
    /// occurs, no node types are registered or updated.
    ///
    /// - `allow_update`: whether to fail if node already exists or to update
    ///   it
    ///
    /// # Errors
    ///
    /// - `InvalidNodeTypeDefinitionException`: if a
    ///   `NodeTypeDefinitionInterface` within the Collection is invalid or if
    ///   the Collection contains an object of a type other than
    ///   `NodeTypeDefinitionInterface`
    /// - `NodeTypeExistsException`: if `allowUpdate` is false and a
    ///   `NodeTypeDefinition` within the Collection specifies a node type
    ///   name that is already registered
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `RepositoryException`: if another error occurs
    fn register_node_types(
        &self,
        definitions: &[Arc<dyn NodeTypeDefinitionInterface>],
        allow_update: bool,
    ) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Registers or updates the node type definitions as per the Compact Node
    /// Definition (CND) given by the supplied string.
    ///
    /// This method is used to register or update a set of node types with
    /// mutual dependencies. Returns an iterator over the resulting `NodeType`
    /// objects.
    ///
    /// The effect of the method is "all or nothing"; if an error occurs, no
    /// node types are registered or updated.
    ///
    /// A simple example is
    /// `<'phpcr'='http://www.doctrine-project.org/projects/phpcr_odm'>`
    /// `[phpcr:managed]` mixin
    ///
    /// - `phpcr:class` (string)
    ///
    /// For full documentation of the format, see
    /// <http://jackrabbit.apache.org/node-type-notation.html>
    ///
    /// PHPCR Note: Rather than doing mixed arguments we decided to name this
    /// method explicitly different, as we have no operator overloading in
    /// PHP.
    ///
    /// - `cnd`: containing the node type definitions in CND format
    /// - `allow_update`: whether existing node type definitions should be
    ///   modified/updated
    ///
    /// # Errors
    ///
    /// - `InvalidNodeTypeDefinitionException`: if a `NodeTypeDefinition`
    ///   within the CND is invalid
    /// - `NodeTypeExistsException`: if `allowUpdate` is false and a the
    ///   `NodeTypeDefinition` within the CND string specifies a node type
    ///   name that is already registered
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `RepositoryException`: if another error occurs
    fn register_node_types_cnd(
        &self,
        cnd: &str,
        allow_update: bool,
    ) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Unregisters the specified node type.
    ///
    /// - `name`: the name of the node type to be removed from the registry
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `NoSuchNodeTypeException`: if no registered node type exists with
    ///   the specified name
    /// - `RepositoryException`: if another error occurs
    fn unregister_node_type(&self, name: &str) -> Result<(), Thrown>;

    /// Unregisters the specified set of node types.
    ///
    /// Used to unregister a set of node types with mutual dependencies.
    ///
    /// - `names`: list of node type names to be removed from the registry
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support node type registration
    /// - `NoSuchNodeTypeException`: if one of the names listed is not a
    ///   registered node type
    /// - `RepositoryException`: if another error occurs
    fn unregister_node_types(&self, names: &[String]) -> Result<(), Thrown>;

    /// `foreach` over the object: the node types, by name.
    fn get_iterator(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
}
