//! `PHPCR\NodeType\PropertyDefinitionTemplateInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeType/PropertyDefinitionTemplateInterface.php

use php2rs_compatibility_tools::value::Value;

use crate::node_type::PropertyDefinitionInterface;

/// The `PropertyDefinitionTemplate` interface extends `PropertyDefinition`
/// with the addition of write methods.
///
/// They enable the characteristics of a child property definition to be
/// set, after which the `PropertyDefinitionTemplate` is added to a
/// `NodeTypeTemplate`.
///
/// See the corresponding get methods for each attribute in
/// `PropertyDefinition` for the default values assumed when a new empty
/// `PropertyDefinitionTemplate` is created (as opposed to one extracted from
/// an existing `NodeType`).
pub trait PropertyDefinitionTemplateInterface: PropertyDefinitionInterface {
    /// Sets the name of the property.
    ///
    /// - `name`: the name of the property definition template
    fn set_name(&self, name: &str);

    /// Sets the auto-create status of the property.
    ///
    /// - `auto_created`: flag to set the ability to be automatically created
    fn set_auto_created(&self, auto_created: bool);

    /// Sets the mandatory status of the property.
    ///
    /// - `mandatory`: the mandatory status of the property
    fn set_mandatory(&self, mandatory: bool);

    /// Sets the on-parent-version status of the property.
    ///
    /// - `opv`: an int constant member of `OnParentVersionAction`
    fn set_on_parent_version(&self, opv: i64);

    /// Sets the protected status of the property.
    ///
    /// - `protected_status`: the protection status of the property
    fn set_protected(&self, protected_status: bool);

    /// Sets the required type of the property.
    ///
    /// - `type`: an integer constant member of `PropertyType`
    fn set_required_type(&self, r#type: i64);

    /// Sets the value constraints of the property.
    ///
    /// - `constraints`: list of constrains registered on the property
    fn set_value_constraints(&self, constraints: &[String]);

    /// Sets the default value (or values, in the case of a multi-value
    /// property) of the property.
    ///
    /// - `default_values`: a List of values in the correct type for this
    ///   property
    fn set_default_values(&self, default_values: &[Value]);

    /// Sets the multi-value status of the property.
    ///
    /// - `multiple`: the status of the ability to store multiple values
    fn set_multiple(&self, multiple: bool);

    /// Sets the queryable status of the property.
    ///
    /// - `operators`: an array of String constants
    ///   `PropertyDefinition::getAvailableQueryOperators()`
    fn set_available_query_operators(&self, operators: &[String]);

    /// Sets the full-text-searchable status of the property.
    ///
    /// - `full_text_searchable`: The status of the ability to be
    ///   fulltext-searchable..
    fn set_full_text_searchable(&self, full_text_searchable: bool);

    /// Sets the query-orderable status of the property.
    ///
    /// - `query_orderable`: the status of the ability being query-orderable
    fn set_query_orderable(&self, query_orderable: bool);
}
