//! `PHPCR\NodeType\NodeDefinitionTemplateInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/NodeDefinitionTemplateInterface.php

use crate::node_type::NodeDefinitionInterface;

/// The `NodeDefinitionTemplate` interface extends `NodeDefinition` with the
/// addition of write methods.
///
/// They enable the characteristics of a child node definition to be set,
/// after which the `NodeDefinitionTemplate` is added to a
/// `NodeTypeTemplate`.
///
/// See the corresponding get methods for each attribute in `NodeDefinition`
/// for the default values assumed when a new empty `NodeDefinitionTemplate`
/// is created (as opposed to one extracted from an existing `NodeType`).
pub trait NodeDefinitionTemplateInterface: NodeDefinitionInterface {
    /// Sets the name of the node.
    ///
    /// - `name`: the name of the node
    fn set_name(&self, name: &str);

    /// Sets the auto-create status of the node.
    ///
    /// - `auto_created`: the status the autocreate attribute of the node
    ///   shall have
    fn set_auto_created(&self, auto_created: bool);

    /// Sets the mandatory status of the node.
    ///
    /// - `mandatory`: the status of the mandatory attribute
    fn set_mandatory(&self, mandatory: bool);

    /// Sets the on-parent-version status of the node.
    ///
    /// - `opv`: an integer constant member of `OnParentVersionAction`
    fn set_on_parent_version(&self, opv: i64);

    /// Sets the protected status of the node.
    ///
    /// - `protected_status`: the status of the protected attribute
    fn set_protected(&self, protected_status: bool);

    /// Sets the names of the required primary types of this node.
    ///
    /// - `required_primary_type_names`: list of primary type names to be
    ///   registered
    fn set_required_primary_type_names(&self, required_primary_type_names: &[String]);

    /// Sets the name of the default primary type of this node.
    ///
    /// - `default_primary_type_name`: the name of a primary type name to be
    ///   registered
    fn set_default_primary_type_name(&self, default_primary_type_name: Option<&str>);

    /// Sets the same-name sibling status of this node.
    ///
    /// - `allow_same_name_siblings`: Whether same-name siblings of this node
    ///   should be allowed
    fn set_same_name_siblings(&self, allow_same_name_siblings: bool);
}
