//! `PHPCR\Query\QOM\QueryObjectModelFactoryInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QOM/QueryObjectModelFactoryInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::query::qom::{
    AndInterface, BindVariableValueInterface, ChildNodeInterface, ChildNodeJoinConditionInterface,
    ColumnInterface, ComparisonInterface, ConstraintInterface, DescendantNodeInterface,
    DescendantNodeJoinConditionInterface, DynamicOperandInterface, EquiJoinConditionInterface,
    FullTextSearchInterface, FullTextSearchScoreInterface, JoinConditionInterface, JoinInterface,
    LengthInterface, LiteralInterface, LowerCaseInterface, NodeLocalNameInterface,
    NodeNameInterface, NotInterface, OrInterface, OrderingInterface, PropertyExistenceInterface,
    PropertyValueInterface, QueryObjectModelInterface, SameNodeInterface,
    SameNodeJoinConditionInterface, SelectorInterface, SourceInterface, StaticOperandInterface,
    UpperCaseInterface,
};

/// A `QueryObjectModelFactory` creates instances of the JCR query object
/// model.
///
/// Refer to `QueryObjectModelInterface` for a description of the query object
/// model.
pub trait QueryObjectModelFactoryInterface: Any + fmt::Debug + Send + Sync {
    /// Creates a query with one or more selectors.
    ///
    /// If source is a selector, that selector is the default selector of the
    /// query. Otherwise the query does not have a default selector.
    ///
    /// If the query is invalid, this method throws an
    /// `InvalidQueryException`. See the individual QOM factory methods for
    /// the validity criteria of each query element.
    ///
    /// - `source`: the Selector or the node-tuple Source
    /// - `constraint`: the constraint, null to have no constraint
    /// - `columns`: the array of Column definitions to return in the result.
    ///   empty array is equivalent to the `*` in SQL2, meaning some fields.
    ///
    /// Returns the query.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test and
    ///   the parameters given fail that test. See the individual QOM factory
    ///   methods for the validity criteria of each query element.
    /// - `RepositoryException`: if another error occurs
    fn create_query(
        &self,
        source: &Arc<dyn SourceInterface>,
        constraint: Option<&Arc<dyn ConstraintInterface>>,
        orderings: &[Arc<dyn OrderingInterface>],
        columns: &[Arc<dyn ColumnInterface>],
    ) -> Result<Arc<dyn QueryObjectModelInterface>, Thrown>;

    /// Selects a subset of the nodes in the repository based on node type.
    ///
    /// The query is invalid if `$nodeTypeName` or `$selectorName` is not a
    /// syntactically valid JCR name.
    ///
    /// The query is invalid if `$selectorName` is identical to the name of
    /// another selector in the query.
    ///
    /// If `$nodeTypeName` is a valid JCR name but not the name of a node type
    /// available in the repository, the query is valid but the selector
    /// selects no nodes.
    ///
    /// - `selector_name`: the selector name
    /// - `node_type_name`: the name of the required node type
    ///
    /// Returns the selector.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn selector(
        &self,
        selector_name: &str,
        node_type_name: &str,
    ) -> Result<Arc<dyn SelectorInterface>, Thrown>;

    /// Performs a join between two node-tuple sources.
    ///
    /// The query is invalid if `$left` is the same source as `$right`.
    ///
    /// - `left`: the left node-tuple source
    /// - `right`: the right node-tuple source
    /// - `join_type`: one of `QueryObjectModelConstants.JCR_JOIN_TYPE_*`
    /// - `join_condition`: the join condition
    ///
    /// Returns the join.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn join(
        &self,
        left: &Arc<dyn SourceInterface>,
        right: &Arc<dyn SourceInterface>,
        join_type: &str,
        join_condition: &Arc<dyn JoinConditionInterface>,
    ) -> Result<Arc<dyn JoinInterface>, Thrown>;

    /// Tests whether the value of a property in a first selector is equal to
    /// the value of a property in a second selector.
    ///
    /// The query is invalid if:
    ///
    /// - `$selector1` is not the name of a selector in the query, or
    /// - `$selector2` is not the name of a selector in the query, or
    /// - `$selector1` is the same as `$selector2`, or
    /// - `$property1` is not a syntactically valid JCR name, or
    /// - `$property2` is not a syntactically valid JCR name, or
    /// - the value of `$property1` is not the same property type as the value
    ///   of `$property2`, or
    /// - `$property1` is a multi-valued property, or
    /// - `$property2` is a multi-valued property, or
    /// - `$property1` is a BINARY property, or
    /// - `$property2` is a BINARY property.
    ///
    /// - `selector1_name`: the name of the first selector
    /// - `property1_name`: the property name in the first selector
    /// - `selector2_name`: the name of the second selector
    /// - `property2_name`: the property name in the second selector
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn equi_join_condition(
        &self,
        selector1_name: &str,
        property1_name: &str,
        selector2_name: &str,
        property2_name: &str,
    ) -> Result<Arc<dyn EquiJoinConditionInterface>, Thrown>;

    /// Tests whether a first selector's node is the same as a node identified
    /// by relative path from a second selector's node.
    ///
    /// The query is invalid if:
    ///
    /// - `$selector1` is not the name of a selector in the query, or
    /// - `$selector2` is not the name of a selector in the query, or
    /// - `$selector1` is the same as `$selector2`, or
    /// - `$selector2Path` is not a syntactically valid relative path. Note:
    ///   however, that if the path is syntactically valid but does not
    ///   identify a node visible to the current session, the query is valid
    ///   but the constraint is not satisfied.
    ///
    /// - `selector1_name`: the name of the first selector
    /// - `selector2_name`: the name of the second selector
    /// - `selector2_path`: the path relative to the second selector
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn same_node_join_condition(
        &self,
        selector1_name: &str,
        selector2_name: &str,
        selector2_path: Option<&str>,
    ) -> Result<Arc<dyn SameNodeJoinConditionInterface>, Thrown>;

    /// Tests whether a first selector's node is a child of a second
    /// selector's node.
    ///
    /// The query is invalid if:
    ///
    /// - `$childSelector` is not the name of a selector in the query
    /// - `$parentSelector` is not the name of a selector in the query
    /// - `$childSelector` is the same as `$parentSelector`
    ///
    /// - `child_selector_name`: the name of the child selector
    /// - `parent_selector_name`: the name of the parent selector
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn child_node_join_condition(
        &self,
        child_selector_name: &str,
        parent_selector_name: &str,
    ) -> Result<Arc<dyn ChildNodeJoinConditionInterface>, Thrown>;

    /// Tests whether a first selector's node is a descendant of a second
    /// selector's node.
    ///
    /// The query is invalid if:
    ///
    /// - `$descendantSelector` is not the name of a selector in the query
    /// - `$ancestorSelector` is not the name of a selector in the query
    /// - `$descendantSelector` is the same as `$ancestorSelector`
    ///
    /// - `descendant_selector_name`: the name of the descendant selector
    /// - `ancestor_selector_name`: the name of the ancestor selector
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn descendant_node_join_condition(
        &self,
        descendant_selector_name: &str,
        ancestor_selector_name: &str,
    ) -> Result<Arc<dyn DescendantNodeJoinConditionInterface>, Thrown>;

    /// Performs a logical conjunction of two other constraints.
    ///
    /// - `constraint1`: the first constraint
    /// - `constraint2`: the second constraint
    ///
    /// Returns the And constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn and_constraint(
        &self,
        constraint1: &Arc<dyn ConstraintInterface>,
        constraint2: &Arc<dyn ConstraintInterface>,
    ) -> Result<Arc<dyn AndInterface>, Thrown>;

    /// Performs a logical disjunction of two other constraints.
    ///
    /// - `constraint1`: the first constraint
    /// - `constraint2`: the second constraint
    ///
    /// Returns the Or constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn or_constraint(
        &self,
        constraint1: &Arc<dyn ConstraintInterface>,
        constraint2: &Arc<dyn ConstraintInterface>,
    ) -> Result<Arc<dyn OrInterface>, Thrown>;

    /// Performs a logical negation of another constraint.
    ///
    /// - `constraint`: the constraint to be negated
    ///
    /// Returns the Not constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn not_constraint(
        &self,
        constraint: &Arc<dyn ConstraintInterface>,
    ) -> Result<Arc<dyn NotInterface>, Thrown>;

    /// Filters node-tuples based on the outcome of a binary operation.
    ///
    /// - `operand1`: the first operand
    /// - `operator`: the operator; one of
    ///   `QueryObjectModelConstants.JCR_OPERATOR_*`
    /// - `operand2`: the second operand
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn comparison(
        &self,
        operand1: &Arc<dyn DynamicOperandInterface>,
        operator: &str,
        operand2: &Arc<dyn StaticOperandInterface>,
    ) -> Result<Arc<dyn ComparisonInterface>, Thrown>;

    /// Tests the existence of a property in the specified or default
    /// selector.
    ///
    /// The query is invalid if:
    ///
    /// - `$propertyName` is not a syntactically valid JCR name
    /// - `$selectorName` is not the name of a selector in the query
    ///
    /// - `selector_name`: the selector name
    /// - `property_name`: the property name
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn property_existence(
        &self,
        selector_name: &str,
        property_name: &str,
    ) -> Result<Arc<dyn PropertyExistenceInterface>, Thrown>;

    /// Performs a full-text search against the specified or default selector.
    ///
    /// The query is invalid if:
    ///
    /// - `$selectorName` is not the name of a selector in the query
    /// - `$propertyName` is specified but is not a syntactically valid JCR
    ///   name
    /// - `$fullTextSearchExpression` does not conform to the full text search
    ///   grammar
    ///
    /// If `$propertyName` is specified but, for a node-tuple, the selector
    /// node does not have a property named `$propertyName`, the query is
    /// valid but the constraint is not satisfied.
    ///
    /// - `selector_name`: the selector name
    /// - `property_name`: the property name, or null to search all full-text
    ///   indexed properties of the node (or node subgraph, in some
    ///   implementations);
    /// - `full_text_search_expression`: the full-text search expression
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn full_text_search(
        &self,
        selector_name: &str,
        property_name: Option<&str>,
        full_text_search_expression: &str,
    ) -> Result<Arc<dyn FullTextSearchInterface>, Thrown>;

    /// Tests whether a node in the specified or default selector is reachable
    /// by a specified absolute path.
    ///
    /// The query is invalid if:
    ///
    /// - `$selectorName` is not the name of a selector in the query
    /// - `$path` is not a syntactically valid absolute path. Note: however,
    ///   that if the path is syntactically valid but does not identify a node
    ///   in the repository (or the node is not visible to this session,
    ///   because of access control constraints), the query is valid but the
    ///   constraint is not satisfied.
    ///
    /// - `selector_name`: the selector name
    /// - `path`: an absolute path
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query is invalid
    /// - `RepositoryException`: if the operation otherwise fails
    fn same_node(
        &self,
        selector_name: &str,
        path: &str,
    ) -> Result<Arc<dyn SameNodeInterface>, Thrown>;

    /// Tests whether a node in the specified or default selector is a child
    /// of a node reachable by a specified absolute path.
    ///
    /// The query is invalid if:
    ///
    /// - `$selectorName` is not the name of a selector in the query
    /// - `$path` is not a syntactically valid absolute path Note: however,
    ///   that if the path is syntactically valid but does not identify a node
    ///   in the repository (or the node is not visible to this session,
    ///   because of access control constraints), the query is valid but the
    ///   constraint is not satisfied.
    ///
    /// - `selector_name`: the selector name
    /// - `path`: an absolute path
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn child_node(
        &self,
        selector_name: &str,
        path: &str,
    ) -> Result<Arc<dyn ChildNodeInterface>, Thrown>;

    /// Tests whether a node in the specified or default selector is a
    /// descendant of a node reachable by a specified absolute path.
    ///
    /// The query is invalid if:
    ///
    /// - `$selectorName` is not the name of a selector in the query
    /// - `$path` is not a syntactically valid absolute path Note: however,
    ///   that if the path is syntactically valid but does not identify a node
    ///   in the repository (or the node is not visible to this session,
    ///   because of access control constraints), the query is valid but the
    ///   constraint is not satisfied.
    ///
    /// - `selector_name`: the selector name
    /// - `path`: an absolute path
    ///
    /// Returns the constraint.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn descendant_node(
        &self,
        selector_name: &str,
        path: &str,
    ) -> Result<Arc<dyn DescendantNodeInterface>, Thrown>;

    /// Evaluates to the value (or values, if multi-valued) of a property in
    /// the specified or default selector.
    ///
    /// The query is invalid if:
    ///
    /// - `$selectorName` is not the name of a selector in the query
    /// - `$propertyName` is not a syntactically valid JCR name
    ///
    /// - `selector_name`: the selector name
    /// - `property_name`: the property name
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query is invalid
    /// - `RepositoryException`: if the operation otherwise fails
    fn property_value(
        &self,
        selector_name: &str,
        property_name: &str,
    ) -> Result<Arc<dyn PropertyValueInterface>, Thrown>;

    /// Evaluates to the length (or lengths, if multi-valued) of a property.
    ///
    /// - `property_value`: the property value for which to compute the length
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn length(
        &self,
        property_value: &Arc<dyn PropertyValueInterface>,
    ) -> Result<Arc<dyn LengthInterface>, Thrown>;

    /// Evaluates to a NAME value equal to the prefix-qualified name of a node
    /// in the specified or default selector.
    ///
    /// The query is invalid if `$selectorName` is not the name of a selector
    /// in the query.
    ///
    /// - `selector_name`: the selector name
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn node_name(&self, selector_name: &str) -> Result<Arc<dyn NodeNameInterface>, Thrown>;

    /// Evaluates to a NAME value equal to the local (unprefixed) name of a
    /// node in the specified or default selector.
    ///
    /// The query is invalid if `$selectorName` is not the name of a selector
    /// in the query.
    ///
    /// - `selector_name`: the selector name
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query is invalid
    /// - `RepositoryException`: if the operation otherwise fails
    fn node_local_name(
        &self,
        selector_name: &str,
    ) -> Result<Arc<dyn NodeLocalNameInterface>, Thrown>;

    /// Evaluates to a DOUBLE value equal to the full-text search score of a
    /// node in the specified or default selector.
    ///
    /// The query is invalid if `$selectorName` is not the name of a selector
    /// in the query.
    ///
    /// - `selector_name`: the selector name
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn full_text_search_score(
        &self,
        selector_name: &str,
    ) -> Result<Arc<dyn FullTextSearchScoreInterface>, Thrown>;

    /// Evaluates to the lower-case string value (or values, if multi-valued)
    /// of an operand.
    ///
    /// - `operand`: the operand whose value is converted to a lower-case
    ///   string
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn lower_case(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn LowerCaseInterface>, Thrown>;

    /// Evaluates to the upper-case string value (or values, if multi-valued)
    /// of an operand.
    ///
    /// - `operand`: the operand whose value is converted to a upper-case
    ///   string
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn upper_case(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn UpperCaseInterface>, Thrown>;

    /// Evaluates to the value of a bind variable.
    ///
    /// The query is invalid if `$bindVariableName` is not a valid JCR prefix.
    ///
    /// - `bind_variable_name`: the bind variable name
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn bind_variable(
        &self,
        bind_variable_name: &str,
    ) -> Result<Arc<dyn BindVariableValueInterface>, Thrown>;

    /// Evaluates to a literal value.
    ///
    /// The query is invalid if no value is bound to `$literalValue`.
    ///
    /// - `literal_value`: the value
    ///
    /// Returns the operand.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if a particular validity test is possible
    ///   on this method, the implementation chooses to perform that test (and
    ///   not leave it until later) on `createQuery`, and the parameters given
    ///   fail that test
    /// - `RepositoryException`: if the operation otherwise fails
    fn literal(&self, literal_value: &Value) -> Result<Arc<dyn LiteralInterface>, Thrown>;

    /// Orders by the value of the specified operand, in ascending order.
    ///
    /// The query is invalid if `$operand` does not evaluate to a scalar
    /// value.
    ///
    /// - `operand`: the operand by which to order
    ///
    /// Returns the ordering.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query is invalid
    /// - `RepositoryException`: if the operation otherwise fails
    fn ascending(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn OrderingInterface>, Thrown>;

    /// Orders by the value of the specified operand, in descending order.
    ///
    /// The query is invalid if `$operand` does not evaluate to a scalar
    /// value.
    ///
    /// - `operand`: the operand by which to order
    ///
    /// Returns the ordering.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query is invalid
    /// - `RepositoryException`: if the operation otherwise fails
    fn descending(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn OrderingInterface>, Thrown>;

    /// Identifies a property in the specified or default selector to include
    /// in the tabular view of query results.
    ///
    /// The column name is the property name if not given.
    ///
    /// The query is invalid if:
    ///
    /// - `$selectorName` is not the name of a selector in the query
    /// - `$propertyName` is specified but it is not a syntactically valid JCR
    ///   name
    /// - `$propertyName` is specified but does not evaluate to a scalar value
    /// - `$propertyName` is specified but `$columnName` is omitted
    /// - `$propertyName` is omitted but `$columnName` is specified
    /// - the columns in the tabular view are not uniquely named, whether
    ///   those column names are specified by `$columnName` (if
    ///   `$propertyName` is specified) or generated as described above (if
    ///   `$propertyName` is omitted).
    ///
    /// If `$propertyName` is specified but, for a node-tuple, the selector
    /// node does not have a property named `$propertyName`, the query is
    /// valid and the column has null value.
    ///
    /// - `selector_name`: the selector name
    /// - `property_name`: the property name, or null to include a column for
    ///   each single-value non-residual property of the selector's node type
    /// - `column_name`: the column name; must be null if `propertyName` is
    ///   null, otherwise must be the the column name for this property
    ///
    /// Returns the column.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query has no default selector or is
    ///   otherwise invalid
    /// - `RepositoryException`: if the operation otherwise fails
    fn column(
        &self,
        selector_name: &str,
        property_name: Option<&str>,
        column_name: Option<&str>,
    ) -> Result<Arc<dyn ColumnInterface>, Thrown>;
}
