//! `PHPCR\NodeType\NodeDefinitionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NodeDefinitionInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::node_type::{ItemDefinitionInterface, NodeTypeInterface};

/// A node definition.
///
/// Used in node type definitions.
pub trait NodeDefinitionInterface: ItemDefinitionInterface {
    /// Gets the minimum set of primary node types that the child node must
    /// have.
    ///
    /// Returns an array to support those implementations with multiple
    /// inheritance. This method never returns an empty array. If this node
    /// definition places no requirements on the primary node type, then this
    /// method will return an array containing only the `NodeType` object
    /// representing `nt:base`, which is the base of all primary node types
    /// and therefore constitutes the least restrictive node type requirement.
    /// Note that any particular node instance still has only one assigned
    /// primary node type, but in multiple-inheritance- supporting
    /// implementations the `RequiredPrimaryTypes` attribute can be used to
    /// restrict that assigned node type to be a subtype of all of a specified
    /// set of node types. In implementations that support node type
    /// registration an `NodeDefinition` object may be acquired (in the form
    /// of a `NodeDefinitionTemplate`) that is not attached to a live
    /// `NodeType`. In such cases this method returns null.
    ///
    /// Returns an array of `NodeType` objects.
    fn get_required_primary_types(&self)
    -> Result<Option<Vec<Arc<dyn NodeTypeInterface>>>, Thrown>;

    /// Returns the names of the required primary node types.
    ///
    /// If this `NodeDefinition` is acquired from a live `NodeType` this list
    /// will reflect the node types returned by `getRequiredPrimaryTypes`,
    /// above.
    ///
    /// If this `NodeDefinition` is actually a `NodeDefinitionTemplate` that
    /// is not part of a registered node type, then this method will return
    /// the required primary types as set in that template. If that template
    /// is a newly-created empty one, then this method will return null.
    fn get_required_primary_type_names(&self) -> Option<Vec<String>>;

    /// Gets the default primary node type that will be assigned to the child
    /// node if it is created without an explicitly specified primary node
    /// type.
    ///
    /// This node type must be a subtype of (or the same type as) the node
    /// types returned by `getRequiredPrimaryTypes`. If null is returned this
    /// indicates that no default primary type is specified and that therefore
    /// an attempt to create this node without specifying a node type will
    /// throw a `ConstraintViolationException`. In implementations that
    /// support node type registration an `NodeDefinition` object may be
    /// acquired (in the form of a `NodeDefinitionTemplate`) that is not
    /// attached to a live `NodeType`. In such cases this method returns null.
    ///
    /// Returns a `NodeType`.
    fn get_default_primary_type(&self) -> Result<Option<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns the name of the default primary node type.
    ///
    /// If this `NodeDefinition` is acquired from a live `NodeType` this list
    /// will reflect the `NodeType` returned by `getDefaultPrimaryType`,
    /// above.
    ///
    /// If this `NodeDefinition` is actually a `NodeDefinitionTemplate` that
    /// is not part of a registered node type, then this method will return
    /// the required primary types as set in that template. If that template
    /// is a newly-created empty one, then this method will return null.
    ///
    /// Returns the name of the default primary type.
    fn get_default_primary_type_name(&self) -> Option<String>;

    /// Reports whether this child node can have same-name siblings.
    ///
    /// In other words, whether the parent node can have more than one child
    /// node of this name. If this `NodeDefinition` is actually a
    /// `NodeDefinitionTemplate` that is not part of a registered node type,
    /// then this method will return the same name siblings status as set in
    /// that template. If that template is a newly-created empty one, then
    /// this method will return false.
    ///
    /// Returns true, if the node my have a same-name sibling, else false.
    fn allows_same_name_siblings(&self) -> bool;
}
