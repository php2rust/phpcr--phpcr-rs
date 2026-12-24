//! Mocks of the interfaces, for the tests of code that uses PHPCR
//! (PHPUnit's `createMock()`), made with `mockall`. The feature `mocks`
//! turns them on.
//!
//! A call that has no expectation panics, where PHPUnit gives a default
//! value.
//!
//! Upstream: none

#![allow(
    clippy::ref_option,
    clippy::ref_option_ref,
    clippy::struct_field_names,
    reason = "the code that `mock!` writes"
)]

use std::sync::Arc;

use mockall::mock;
use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};

use crate::lock::LockManagerInterface;
use crate::node_type::{
    ItemDefinitionInterface, NodeDefinitionInterface, NodeDefinitionTemplateInterface,
    NodeTypeDefinitionInterface, NodeTypeInterface, NodeTypeManagerInterface,
    NodeTypeTemplateInterface, PropertyDefinitionInterface, PropertyDefinitionTemplateInterface,
};
use crate::observation::ObservationManagerInterface;
use crate::query::qom::{
    AndInterface, BindVariableValueInterface, ChildNodeInterface, ChildNodeJoinConditionInterface,
    ColumnInterface, ComparisonInterface, ConstraintInterface, DescendantNodeInterface,
    DescendantNodeJoinConditionInterface, DynamicOperandInterface, EquiJoinConditionInterface,
    FullTextSearchInterface, FullTextSearchScoreInterface, JoinConditionInterface, JoinInterface,
    LengthInterface, LiteralInterface, LowerCaseInterface, NodeLocalNameInterface,
    NodeNameInterface, NotInterface, OrInterface, OrderingInterface, PropertyExistenceInterface,
    PropertyValueInterface, QueryObjectModelFactoryInterface, QueryObjectModelInterface,
    SameNodeInterface, SameNodeJoinConditionInterface, SelectorInterface, SourceInterface,
    StaticOperandInterface, UpperCaseInterface,
};
use crate::query::{
    Prefetch, QueryInterface, QueryManagerInterface, QueryResultInterface, RowInterface,
};
use crate::retention::RetentionManagerInterface;
use crate::security::AccessControlManagerInterface;
use crate::transaction::UserTransactionInterface;
use crate::version::VersionManagerInterface;
use crate::{
    CredentialsInterface, Filter, Item, ItemInterface, ItemVisitorInterface, Iter, NamedIter,
    NamespaceRegistryInterface, NodeInterface, OneOrMany, PropertyInterface, RepositoryInterface,
    RepositoryManagerInterface, SessionInterface, WorkspaceInterface,
};

mock! {
    /// A mock of [`NodeInterface`].
    #[derive(Debug)]
    pub Node {}

    impl ItemInterface for Node {
        fn get_path(&self) -> Result<String, Thrown>;
        fn get_name(&self) -> Result<String, Thrown>;
        fn get_ancestor(&self, depth: i64) -> Result<Item, Thrown>;
        fn get_parent(&self) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn get_depth(&self) -> Result<i64, Thrown>;
        fn get_session(&self) -> Result<Arc<dyn SessionInterface>, Thrown>;
        fn is_node(&self) -> bool;
        fn is_new(&self) -> Result<bool, Thrown>;
        fn is_modified(&self) -> Result<bool, Thrown>;
        fn is_same(&self, other_item: &Item) -> Result<bool, Thrown>;
        fn accept(&self, visitor: &mut dyn ItemVisitorInterface) -> Result<(), Thrown>;
        fn revert(&self) -> Result<(), Thrown>;
        fn remove(&self) -> Result<(), Thrown>;
    }

    impl NodeInterface for Node {
        fn add_node<'a>(&self, rel_path: &str, primary_node_type_name: Option<&'a str>) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn add_node_auto_named<'a>(&self, name_hint: Option<&'a str>, primary_node_type_name: Option<&'a str>) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn order_before<'a>(&self, src_child_rel_path: &str, dest_child_rel_path: Option<&'a str>) -> Result<(), Thrown>;
        fn rename(&self, new_name: &str) -> Result<(), Thrown>;
        fn set_property(&self, name: &str, value: &Value, r#type: Option<i64>) -> Result<Arc<dyn PropertyInterface>, Thrown>;
        fn get_node(&self, rel_path: &str) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn get_nodes<'a>(&self, name_filter: Option<&'a Filter>, type_filter: Option<&'a Filter>) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;
        fn get_node_names<'a>(&self, name_filter: Option<&'a Filter>, type_filter: Option<&'a Filter>) -> Result<Iter<String>, Thrown>;
        fn get_property(&self, rel_path: &str) -> Result<Arc<dyn PropertyInterface>, Thrown>;
        fn get_property_value(&self, name: &str, r#type: Option<i64>) -> Result<Value, Thrown>;
        fn get_property_value_with_default(&self, rel_path: &str, default_value: &Value) -> Result<Value, Thrown>;
        fn get_properties<'a>(&self, name_filter: Option<&'a Filter>) -> Result<NamedIter<Arc<dyn PropertyInterface>>, Thrown>;
        fn get_properties_values<'a>(&self, name_filter: Option<&'a Filter>, dereference: bool) -> Result<PhpArray, Thrown>;
        fn get_primary_item(&self) -> Result<Item, Thrown>;
        fn get_identifier(&self) -> Result<String, Thrown>;
        fn get_index(&self) -> Result<i64, Thrown>;
        fn get_references<'a>(&self, name: Option<&'a str>) -> Result<NamedIter<Arc<dyn PropertyInterface>>, Thrown>;
        fn get_weak_references<'a>(&self, name: Option<&'a str>) -> Result<NamedIter<Arc<dyn PropertyInterface>>, Thrown>;
        fn has_node(&self, rel_path: &str) -> Result<bool, Thrown>;
        fn has_property(&self, rel_path: &str) -> Result<bool, Thrown>;
        fn has_nodes(&self) -> Result<bool, Thrown>;
        fn has_properties(&self) -> Result<bool, Thrown>;
        fn get_primary_node_type(&self) -> Result<Arc<dyn NodeTypeInterface>, Thrown>;
        fn get_mixin_node_types(&self) -> Result<Vec<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn is_node_type(&self, node_type_name: &str) -> Result<bool, Thrown>;
        fn set_primary_type(&self, node_type_name: &str) -> Result<(), Thrown>;
        fn add_mixin(&self, mixin_name: &str) -> Result<(), Thrown>;
        fn remove_mixin(&self, mixin_name: &str) -> Result<(), Thrown>;
        fn set_mixins(&self, mixin_names: &[String]) -> Result<(), Thrown>;
        fn can_add_mixin(&self, mixin_name: &str) -> Result<bool, Thrown>;
        fn get_definition(&self) -> Result<Arc<dyn NodeDefinitionInterface>, Thrown>;
        fn update(&self, src_workspace: &str) -> Result<(), Thrown>;
        fn get_corresponding_node_path(&self, workspace_name: &str) -> Result<String, Thrown>;
        fn get_shared_set(&self) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;
        fn remove_shared_set(&self) -> Result<(), Thrown>;
        fn remove_share(&self) -> Result<(), Thrown>;
        fn is_checked_out(&self) -> Result<bool, Thrown>;
        fn is_locked(&self) -> Result<bool, Thrown>;
        fn follow_lifecycle_transition(&self, transition: &str) -> Result<(), Thrown>;
        fn get_allowed_lifecycle_transitions(&self) -> Result<Vec<String>, Thrown>;
    }
}

mock! {
    /// A mock of [`PropertyInterface`].
    #[derive(Debug)]
    pub Property {}

    impl ItemInterface for Property {
        fn get_path(&self) -> Result<String, Thrown>;
        fn get_name(&self) -> Result<String, Thrown>;
        fn get_ancestor(&self, depth: i64) -> Result<Item, Thrown>;
        fn get_parent(&self) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn get_depth(&self) -> Result<i64, Thrown>;
        fn get_session(&self) -> Result<Arc<dyn SessionInterface>, Thrown>;
        fn is_node(&self) -> bool;
        fn is_new(&self) -> Result<bool, Thrown>;
        fn is_modified(&self) -> Result<bool, Thrown>;
        fn is_same(&self, other_item: &Item) -> Result<bool, Thrown>;
        fn accept(&self, visitor: &mut dyn ItemVisitorInterface) -> Result<(), Thrown>;
        fn revert(&self) -> Result<(), Thrown>;
        fn remove(&self) -> Result<(), Thrown>;
    }

    impl PropertyInterface for Property {
        fn set_value(&self, value: &Value, r#type: Option<i64>) -> Result<(), Thrown>;
        fn add_value(&self, value: &Value) -> Result<(), Thrown>;
        fn get_value(&self) -> Result<Value, Thrown>;
        fn get_string(&self) -> Result<OneOrMany<PhpString>, Thrown>;
        fn get_binary(&self) -> Result<OneOrMany<Resource>, Thrown>;
        fn get_long(&self) -> Result<OneOrMany<i64>, Thrown>;
        fn get_double(&self) -> Result<OneOrMany<f64>, Thrown>;
        fn get_decimal(&self) -> Result<OneOrMany<PhpString>, Thrown>;
        fn get_date(&self) -> Result<OneOrMany<Value>, Thrown>;
        fn get_boolean(&self) -> Result<OneOrMany<bool>, Thrown>;
        fn get_node(&self) -> Result<OneOrMany<Arc<dyn NodeInterface>>, Thrown>;
        fn get_property(&self) -> Result<OneOrMany<Arc<dyn PropertyInterface>>, Thrown>;
        fn get_length(&self) -> Result<OneOrMany<i64>, Thrown>;
        fn get_definition(&self) -> Result<Arc<dyn PropertyDefinitionInterface>, Thrown>;
        fn get_type(&self) -> Result<i64, Thrown>;
        fn is_multiple(&self) -> Result<bool, Thrown>;
        fn get_iterator(&self) -> Result<Iter<Value>, Thrown>;
    }
}

mock! {
    /// A mock of [`ItemVisitorInterface`].
    #[derive(Debug)]
    pub ItemVisitor {}

    impl ItemVisitorInterface for ItemVisitor {
        fn visit(&mut self, item: &Item) -> Result<(), Thrown>;
    }
}

mock! {
    /// A mock of [`SessionInterface`].
    #[derive(Debug)]
    pub Session {}

    impl SessionInterface for Session {
        fn get_repository(&self) -> Result<Arc<dyn RepositoryInterface>, Thrown>;
        fn get_user_id(&self) -> Result<Option<String>, Thrown>;
        fn get_attribute_names(&self) -> Result<Vec<String>, Thrown>;
        fn get_attribute(&self, name: &str) -> Result<Value, Thrown>;
        fn get_workspace(&self) -> Result<Arc<dyn WorkspaceInterface>, Thrown>;
        fn get_root_node(&self) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn impersonate(&self, credentials: &Arc<dyn CredentialsInterface>) -> Result<Arc<dyn SessionInterface>, Thrown>;
        fn get_node_by_identifier(&self, id: &str) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn get_nodes_by_identifier(&self, ids: &[String]) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;
        fn get_item(&self, abs_path: &str) -> Result<Item, Thrown>;
        fn get_node(&self, abs_path: &str, depth_hint: i64) -> Result<Arc<dyn NodeInterface>, Thrown>;
        fn get_nodes(&self, abs_paths: &[String]) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;
        fn get_property(&self, abs_path: &str) -> Result<Arc<dyn PropertyInterface>, Thrown>;
        fn get_properties(&self, abs_paths: &[String]) -> Result<NamedIter<Arc<dyn PropertyInterface>>, Thrown>;
        fn item_exists(&self, abs_path: &str) -> Result<bool, Thrown>;
        fn node_exists(&self, abs_path: &str) -> Result<bool, Thrown>;
        fn property_exists(&self, abs_path: &str) -> Result<bool, Thrown>;
        fn r#move(&self, src_abs_path: &str, dest_abs_path: &str) -> Result<(), Thrown>;
        fn remove_item(&self, abs_path: &str) -> Result<(), Thrown>;
        fn save(&self) -> Result<(), Thrown>;
        fn refresh(&self, keep_changes: bool) -> Result<(), Thrown>;
        fn has_pending_changes(&self) -> Result<bool, Thrown>;
        fn has_permission(&self, abs_path: &str, actions: &str) -> Result<bool, Thrown>;
        fn check_permission(&self, abs_path: &str, actions: &str) -> Result<(), Thrown>;
        fn has_capability(&self, method_name: &str, target: &Value, arguments: &[Value]) -> Result<bool, Thrown>;
        fn import_xml(&self, parent_abs_path: &str, uri: &str, uuid_behavior: i64) -> Result<(), Thrown>;
        fn export_system_view(&self, abs_path: &str, stream: &Resource, skip_binary: bool, no_recurse: bool) -> Result<(), Thrown>;
        fn export_document_view(&self, abs_path: &str, stream: &Resource, skip_binary: bool, no_recurse: bool) -> Result<(), Thrown>;
        fn set_namespace_prefix(&self, prefix: &str, uri: &str) -> Result<(), Thrown>;
        fn get_namespace_prefixes(&self) -> Result<Vec<String>, Thrown>;
        fn get_namespace_uri(&self, prefix: &str) -> Result<String, Thrown>;
        fn get_namespace_prefix(&self, uri: &str) -> Result<String, Thrown>;
        fn logout(&self) -> Result<(), Thrown>;
        fn is_live(&self) -> Result<bool, Thrown>;
        fn get_access_control_manager(&self) -> Result<Arc<dyn AccessControlManagerInterface>, Thrown>;
        fn get_retention_manager(&self) -> Result<Arc<dyn RetentionManagerInterface>, Thrown>;
    }
}

mock! {
    /// A mock of [`WorkspaceInterface`].
    #[derive(Debug)]
    pub Workspace {}

    impl WorkspaceInterface for Workspace {
        fn get_session(&self) -> Result<Arc<dyn SessionInterface>, Thrown>;
        fn get_name(&self) -> Result<String, Thrown>;
        fn copy<'a>(&self, src_abs_path: &str, dest_abs_path: &str, src_workspace: Option<&'a str>) -> Result<(), Thrown>;
        fn clone_from(&self, src_workspace: &str, src_abs_path: &str, dest_abs_path: &str, remove_existing: bool) -> Result<(), Thrown>;
        fn r#move(&self, src_abs_path: &str, dest_abs_path: &str) -> Result<(), Thrown>;
        fn remove_item(&self, abs_path: &str) -> Result<(), Thrown>;
        fn get_lock_manager(&self) -> Result<Arc<dyn LockManagerInterface>, Thrown>;
        fn get_query_manager(&self) -> Result<Arc<dyn QueryManagerInterface>, Thrown>;
        fn get_transaction_manager(&self) -> Result<Arc<dyn UserTransactionInterface>, Thrown>;
        fn get_namespace_registry(&self) -> Result<Arc<dyn NamespaceRegistryInterface>, Thrown>;
        fn get_node_type_manager(&self) -> Result<Arc<dyn NodeTypeManagerInterface>, Thrown>;
        fn get_observation_manager(&self) -> Result<Arc<dyn ObservationManagerInterface>, Thrown>;
        fn get_repository_manager(&self) -> Result<Arc<dyn RepositoryManagerInterface>, Thrown>;
        fn get_version_manager(&self) -> Result<Arc<dyn VersionManagerInterface>, Thrown>;
        fn get_accessible_workspace_names(&self) -> Result<Vec<String>, Thrown>;
        fn import_xml(&self, parent_abs_path: &str, uri: &str, uuid_behavior: i64) -> Result<(), Thrown>;
        fn create_workspace<'a>(&self, name: &str, src_workspace: Option<&'a str>) -> Result<(), Thrown>;
        fn delete_workspace(&self, name: &str) -> Result<(), Thrown>;
    }
}

mock! {
    /// A mock of [`RepositoryInterface`].
    #[derive(Debug)]
    pub Repository {}

    impl RepositoryInterface for Repository {
        fn login<'a>(&self, credentials: Option<&'a Arc<dyn CredentialsInterface>>, workspace_name: Option<&'a str>) -> Result<Arc<dyn SessionInterface>, Thrown>;
        fn get_descriptor_keys(&self) -> Result<Vec<String>, Thrown>;
        fn is_standard_descriptor(&self, key: &str) -> Result<bool, Thrown>;
        fn get_descriptor(&self, key: &str) -> Result<Value, Thrown>;
    }
}

mock! {
    /// A mock of [`QueryInterface`].
    #[derive(Debug)]
    pub Query {}

    impl QueryInterface for Query {
        fn bind_value(&self, var_name: &str, value: &Value) -> Result<(), Thrown>;
        fn execute(&self) -> Result<Arc<dyn QueryResultInterface>, Thrown>;
        fn cancel(&self) -> Result<bool, Thrown>;
        fn get_bind_variable_names(&self) -> Result<Vec<String>, Thrown>;
        fn set_limit(&self, limit: i64) -> Result<(), Thrown>;
        fn set_offset(&self, offset: i64) -> Result<(), Thrown>;
        fn get_statement(&self) -> Result<String, Thrown>;
        fn get_language(&self) -> Result<String, Thrown>;
        fn get_stored_query_path(&self) -> Result<Option<String>, Thrown>;
        fn store_as_node(&self, abs_path: &str) -> Result<Arc<dyn NodeInterface>, Thrown>;
    }
}

mock! {
    /// A mock of [`QueryManagerInterface`].
    #[derive(Debug)]
    pub QueryManager {}

    impl QueryManagerInterface for QueryManager {
        fn create_query(&self, statement: &str, language: &str) -> Result<Arc<dyn QueryInterface>, Thrown>;
        fn get_qom_factory(&self) -> Result<Arc<dyn QueryObjectModelFactoryInterface>, Thrown>;
        fn get_query(&self, node: &Arc<dyn NodeInterface>) -> Result<Arc<dyn QueryInterface>, Thrown>;
        fn get_supported_query_languages(&self) -> Result<Vec<String>, Thrown>;
    }
}

mock! {
    /// A mock of [`QueryResultInterface`].
    #[derive(Debug)]
    pub QueryResult {}

    impl QueryResultInterface for QueryResult {
        fn get_column_names(&self) -> Result<Vec<String>, Thrown>;
        fn get_rows(&self) -> Result<Iter<Arc<dyn RowInterface>>, Thrown>;
        fn get_nodes(&self, prefetch: Prefetch) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;
        fn get_selector_names(&self) -> Result<Vec<String>, Thrown>;
        fn get_iterator(&self) -> Result<Iter<Arc<dyn RowInterface>>, Thrown>;
    }
}

mock! {
    /// A mock of [`RowInterface`].
    #[derive(Debug)]
    pub Row {}

    impl RowInterface for Row {
        fn get_values(&self) -> Result<PhpArray, Thrown>;
        fn get_value(&self, column_name: &str) -> Result<Value, Thrown>;
        fn get_node<'a>(&self, selector_name: Option<&'a str>) -> Result<Option<Arc<dyn NodeInterface>>, Thrown>;
        fn get_path<'a>(&self, selector_name: Option<&'a str>) -> Result<Option<String>, Thrown>;
        fn get_score<'a>(&self, selector_name: Option<&'a str>) -> Result<f64, Thrown>;
        fn get_iterator(&self) -> Result<NamedIter<Value>, Thrown>;
    }
}

mock! {
    /// A mock of [`NodeTypeInterface`].
    #[derive(Debug)]
    pub NodeType {}

    impl NodeTypeDefinitionInterface for NodeType {
        fn get_name(&self) -> Option<String>;
        fn get_declared_supertype_names(&self) -> Vec<String>;
        fn is_abstract(&self) -> bool;
        fn is_mixin(&self) -> bool;
        fn has_orderable_child_nodes(&self) -> bool;
        fn is_queryable(&self) -> bool;
        fn get_primary_item_name(&self) -> Option<String>;
        fn get_declared_property_definitions(&self) -> Option<Vec<Arc<dyn PropertyDefinitionInterface>>>;
        fn get_declared_child_node_definitions(&self) -> Option<Vec<Arc<dyn NodeDefinitionInterface>>>;
    }

    impl NodeTypeInterface for NodeType {
        fn get_supertypes(&self) -> Result<Vec<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_supertype_names(&self) -> Result<Vec<String>, Thrown>;
        fn get_declared_supertypes(&self) -> Result<Vec<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_subtypes(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_declared_subtypes(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn is_node_type(&self, node_type_name: &str) -> Result<bool, Thrown>;
        fn get_property_definitions(&self) -> Result<Vec<Arc<dyn PropertyDefinitionInterface>>, Thrown>;
        fn get_child_node_definitions(&self) -> Result<Vec<Arc<dyn NodeDefinitionInterface>>, Thrown>;
        fn can_set_property(&self, property_name: &str, value: &Value) -> Result<bool, Thrown>;
        fn can_add_child_node<'a>(&self, child_node_name: &str, node_type_name: Option<&'a str>) -> Result<bool, Thrown>;
        fn can_remove_node(&self, node_name: &str) -> Result<bool, Thrown>;
        fn can_remove_property(&self, property_name: &str) -> Result<bool, Thrown>;
    }
}

mock! {
    /// A mock of [`NodeTypeManagerInterface`].
    #[derive(Debug)]
    pub NodeTypeManager {}

    impl NodeTypeManagerInterface for NodeTypeManager {
        fn get_node_type(&self, node_type_name: &str) -> Result<Arc<dyn NodeTypeInterface>, Thrown>;
        fn has_node_type(&self, name: &str) -> Result<bool, Thrown>;
        fn get_all_node_types(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_primary_node_types(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_mixin_node_types(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn create_node_type_template<'a>(&self, ntd: Option<&'a Arc<dyn NodeTypeDefinitionInterface>>) -> Result<Arc<dyn NodeTypeTemplateInterface>, Thrown>;
        fn create_node_definition_template(&self) -> Result<Arc<dyn NodeDefinitionTemplateInterface>, Thrown>;
        fn create_property_definition_template(&self) -> Result<Arc<dyn PropertyDefinitionTemplateInterface>, Thrown>;
        fn register_node_type(&self, ntd: &Arc<dyn NodeTypeDefinitionInterface>, allow_update: bool) -> Result<Arc<dyn NodeTypeInterface>, Thrown>;
        fn register_node_types(&self, definitions: &[Arc<dyn NodeTypeDefinitionInterface>], allow_update: bool) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn register_node_types_cnd(&self, cnd: &str, allow_update: bool) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn unregister_node_type(&self, name: &str) -> Result<(), Thrown>;
        fn unregister_node_types(&self, names: &[String]) -> Result<(), Thrown>;
        fn get_iterator(&self) -> Result<NamedIter<Arc<dyn NodeTypeInterface>>, Thrown>;
    }
}

mock! {
    /// A mock of [`PropertyDefinitionInterface`].
    #[derive(Debug)]
    pub PropertyDefinition {}

    impl ItemDefinitionInterface for PropertyDefinition {
        fn get_declaring_node_type(&self) -> Result<Option<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_name(&self) -> Option<String>;
        fn is_auto_created(&self) -> bool;
        fn is_mandatory(&self) -> bool;
        fn get_on_parent_version(&self) -> i64;
        fn is_protected(&self) -> bool;
    }

    impl PropertyDefinitionInterface for PropertyDefinition {
        fn get_required_type(&self) -> i64;
        fn get_value_constraints(&self) -> Option<Vec<String>>;
        fn get_default_values(&self) -> Option<Vec<Value>>;
        fn is_multiple(&self) -> bool;
        fn get_available_query_operators(&self) -> Vec<String>;
        fn is_full_text_searchable(&self) -> bool;
        fn is_query_orderable(&self) -> bool;
    }
}

mock! {
    /// A mock of [`NodeDefinitionInterface`].
    #[derive(Debug)]
    pub NodeDefinition {}

    impl ItemDefinitionInterface for NodeDefinition {
        fn get_declaring_node_type(&self) -> Result<Option<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_name(&self) -> Option<String>;
        fn is_auto_created(&self) -> bool;
        fn is_mandatory(&self) -> bool;
        fn get_on_parent_version(&self) -> i64;
        fn is_protected(&self) -> bool;
    }

    impl NodeDefinitionInterface for NodeDefinition {
        fn get_required_primary_types(&self) -> Result<Option<Vec<Arc<dyn NodeTypeInterface>>>, Thrown>;
        fn get_required_primary_type_names(&self) -> Option<Vec<String>>;
        fn get_default_primary_type(&self) -> Result<Option<Arc<dyn NodeTypeInterface>>, Thrown>;
        fn get_default_primary_type_name(&self) -> Option<String>;
        fn allows_same_name_siblings(&self) -> bool;
    }
}

mock! {
    /// A mock of [`NamespaceRegistryInterface`].
    #[derive(Debug)]
    pub NamespaceRegistry {}

    impl NamespaceRegistryInterface for NamespaceRegistry {
        fn register_namespace(&self, prefix: &str, uri: &str) -> Result<(), Thrown>;
        fn unregister_namespace_by_uri(&self, uri: &str) -> Result<(), Thrown>;
        fn get_namespaces(&self) -> Result<Vec<(String, String)>, Thrown>;
        fn get_prefixes(&self) -> Result<Vec<String>, Thrown>;
        fn get_uris(&self) -> Result<Vec<String>, Thrown>;
        fn get_uri(&self, prefix: &str) -> Result<String, Thrown>;
        fn get_prefix(&self, uri: &str) -> Result<String, Thrown>;
        fn get_iterator(&self) -> Result<NamedIter<String>, Thrown>;
    }
}

mock! {
    /// A mock of [`UserTransactionInterface`].
    #[derive(Debug)]
    pub UserTransaction {}

    impl UserTransactionInterface for UserTransaction {
        fn begin(&self) -> Result<(), Thrown>;
        fn commit(&self) -> Result<(), Thrown>;
        fn in_transaction(&self) -> Result<bool, Thrown>;
        fn rollback(&self) -> Result<(), Thrown>;
        fn set_transaction_timeout(&self, seconds: i64) -> Result<(), Thrown>;
    }
}

mock! {
    /// A mock of [`QueryObjectModelInterface`].
    #[derive(Debug)]
    pub QueryObjectModel {}

    impl QueryInterface for QueryObjectModel {
        fn bind_value(&self, var_name: &str, value: &Value) -> Result<(), Thrown>;
        fn execute(&self) -> Result<Arc<dyn QueryResultInterface>, Thrown>;
        fn cancel(&self) -> Result<bool, Thrown>;
        fn get_bind_variable_names(&self) -> Result<Vec<String>, Thrown>;
        fn set_limit(&self, limit: i64) -> Result<(), Thrown>;
        fn set_offset(&self, offset: i64) -> Result<(), Thrown>;
        fn get_statement(&self) -> Result<String, Thrown>;
        fn get_language(&self) -> Result<String, Thrown>;
        fn get_stored_query_path(&self) -> Result<Option<String>, Thrown>;
        fn store_as_node(&self, abs_path: &str) -> Result<Arc<dyn NodeInterface>, Thrown>;
    }

    impl QueryObjectModelInterface for QueryObjectModel {
        fn get_source(&self) -> Arc<dyn SourceInterface>;
        fn get_constraint(&self) -> Option<Arc<dyn ConstraintInterface>>;
        fn get_orderings(&self) -> Vec<Arc<dyn OrderingInterface>>;
        fn get_columns(&self) -> Vec<Arc<dyn ColumnInterface>>;
    }
}

mock! {
    /// A mock of [`QueryObjectModelFactoryInterface`].
    #[derive(Debug)]
    pub QueryObjectModelFactory {}

    impl QueryObjectModelFactoryInterface for QueryObjectModelFactory {
        fn create_query<'a>(&self, source: &Arc<dyn SourceInterface>, constraint: Option<&'a Arc<dyn ConstraintInterface>>, orderings: &[Arc<dyn OrderingInterface>], columns: &[Arc<dyn ColumnInterface>]) -> Result<Arc<dyn QueryObjectModelInterface>, Thrown>;
        fn selector(&self, selector_name: &str, node_type_name: &str) -> Result<Arc<dyn SelectorInterface>, Thrown>;
        fn join(&self, left: &Arc<dyn SourceInterface>, right: &Arc<dyn SourceInterface>, join_type: &str, join_condition: &Arc<dyn JoinConditionInterface>) -> Result<Arc<dyn JoinInterface>, Thrown>;
        fn equi_join_condition(&self, selector1_name: &str, property1_name: &str, selector2_name: &str, property2_name: &str) -> Result<Arc<dyn EquiJoinConditionInterface>, Thrown>;
        fn same_node_join_condition<'a>(&self, selector1_name: &str, selector2_name: &str, selector2_path: Option<&'a str>) -> Result<Arc<dyn SameNodeJoinConditionInterface>, Thrown>;
        fn child_node_join_condition(&self, child_selector_name: &str, parent_selector_name: &str) -> Result<Arc<dyn ChildNodeJoinConditionInterface>, Thrown>;
        fn descendant_node_join_condition(&self, descendant_selector_name: &str, ancestor_selector_name: &str) -> Result<Arc<dyn DescendantNodeJoinConditionInterface>, Thrown>;
        fn and_constraint(&self, constraint1: &Arc<dyn ConstraintInterface>, constraint2: &Arc<dyn ConstraintInterface>) -> Result<Arc<dyn AndInterface>, Thrown>;
        fn or_constraint(&self, constraint1: &Arc<dyn ConstraintInterface>, constraint2: &Arc<dyn ConstraintInterface>) -> Result<Arc<dyn OrInterface>, Thrown>;
        fn not_constraint(&self, constraint: &Arc<dyn ConstraintInterface>) -> Result<Arc<dyn NotInterface>, Thrown>;
        fn comparison(&self, operand1: &Arc<dyn DynamicOperandInterface>, operator: &str, operand2: &Arc<dyn StaticOperandInterface>) -> Result<Arc<dyn ComparisonInterface>, Thrown>;
        fn property_existence(&self, selector_name: &str, property_name: &str) -> Result<Arc<dyn PropertyExistenceInterface>, Thrown>;
        fn full_text_search<'a>(&self, selector_name: &str, property_name: Option<&'a str>, full_text_search_expression: &str) -> Result<Arc<dyn FullTextSearchInterface>, Thrown>;
        fn same_node(&self, selector_name: &str, path: &str) -> Result<Arc<dyn SameNodeInterface>, Thrown>;
        fn child_node(&self, selector_name: &str, path: &str) -> Result<Arc<dyn ChildNodeInterface>, Thrown>;
        fn descendant_node(&self, selector_name: &str, path: &str) -> Result<Arc<dyn DescendantNodeInterface>, Thrown>;
        fn property_value(&self, selector_name: &str, property_name: &str) -> Result<Arc<dyn PropertyValueInterface>, Thrown>;
        fn length(&self, property_value: &Arc<dyn PropertyValueInterface>) -> Result<Arc<dyn LengthInterface>, Thrown>;
        fn node_name(&self, selector_name: &str) -> Result<Arc<dyn NodeNameInterface>, Thrown>;
        fn node_local_name(&self, selector_name: &str) -> Result<Arc<dyn NodeLocalNameInterface>, Thrown>;
        fn full_text_search_score(&self, selector_name: &str) -> Result<Arc<dyn FullTextSearchScoreInterface>, Thrown>;
        fn lower_case(&self, operand: &Arc<dyn DynamicOperandInterface>) -> Result<Arc<dyn LowerCaseInterface>, Thrown>;
        fn upper_case(&self, operand: &Arc<dyn DynamicOperandInterface>) -> Result<Arc<dyn UpperCaseInterface>, Thrown>;
        fn bind_variable(&self, bind_variable_name: &str) -> Result<Arc<dyn BindVariableValueInterface>, Thrown>;
        fn literal(&self, literal_value: &Value) -> Result<Arc<dyn LiteralInterface>, Thrown>;
        fn ascending(&self, operand: &Arc<dyn DynamicOperandInterface>) -> Result<Arc<dyn OrderingInterface>, Thrown>;
        fn descending(&self, operand: &Arc<dyn DynamicOperandInterface>) -> Result<Arc<dyn OrderingInterface>, Thrown>;
        fn column<'a>(&self, selector_name: &str, property_name: Option<&'a str>, column_name: Option<&'a str>) -> Result<Arc<dyn ColumnInterface>, Thrown>;
    }
}
