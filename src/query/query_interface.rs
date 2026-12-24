//! `PHPCR\Query\QueryInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QueryInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::NodeInterface;
use crate::query::QueryResultInterface;

/// A string constant representing the JCR-JQOM query language.
pub const JCR_JQOM: &str = "JCR-JQOM";

/// A string constant representing the JCR-SQL2 query language.
pub const JCR_SQL2: &str = "JCR-SQL2";

/// A string constant representing the (deprecated in JSR-283) XPATH query
/// language.
pub const XPATH: &str = "xpath";

/// A string constant representing the (deprecated in JSR-283) SQL query
/// language.
pub const SQL: &str = "sql";

/// A Query object.
///
/// PHPCR Note: Instead of the dropped `ValueInterface`, `bindValue` uses
/// native php variables
pub trait QueryInterface: Any + fmt::Debug + Send + Sync {
    /// Binds the given value to the variable named `$varName`.
    ///
    /// - `var_name`: name of variable in query
    /// - `value`: value to bind
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if `$varName` is not a valid variable in
    ///   this query
    /// - `RepositoryException`: if an error occurs
    fn bind_value(&self, var_name: &str, value: &Value) -> Result<(), Thrown>;

    /// Executes this query and returns a `QueryResult` object.
    ///
    /// Returns a `QueryResult` object.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query contains an unbound variable
    /// - `RepositoryException`: if an error occurs
    fn execute(&self) -> Result<Arc<dyn QueryResultInterface>, Thrown>;

    /// This method is used from another thread to halt a currently executing
    /// query.
    ///
    /// This method returns immediately with a boolean return value indicating
    /// whether the query will or will not be cancelled. The actual
    /// cancellation may take place after the method has returned and will do
    /// so by throwing a `RepositoryException` on the thread where
    /// `$query->execute()` is currently blocking.
    ///
    /// Returns true if the query was executing and will be cancelled, or
    /// false if the query cannot not be cancelled because it has either
    /// already finished executing, it has already been cancelled, or the
    /// implementation does not support canceling queries.
    fn cancel(&self) -> Result<bool, Thrown>;

    /// Returns the names of the bind variables in this query.
    ///
    /// If this query does not contains any bind variables then an empty array
    /// is returned.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_bind_variable_names(&self) -> Result<Vec<String>, Thrown>;

    /// Sets the maximum size of the result set to limit.
    ///
    /// - `limit`: the amount of result items to be fetched
    fn set_limit(&self, limit: i64) -> Result<(), Thrown>;

    /// Sets the start offset of the result set to offset.
    ///
    /// - `offset`: the start point of the result set from when the item shall
    ///   be fetched
    fn set_offset(&self, offset: i64) -> Result<(), Thrown>;

    /// Returns the statement defined for this query.
    ///
    /// If the language of this query is string-based (like JCR-SQL2), this
    /// method will return the statement that was used to create this query.
    ///
    /// If the language of this query is JCR-JQOM, this method will return the
    /// JCR-SQL2 equivalent of the JCR-JQOM object tree.
    ///
    /// This is the standard serialization of JCR-JQOM and is also the string
    /// stored in the `jcr:statement` property if the query is persisted. See
    /// `storeAsNode($absPath)`.
    ///
    /// Returns the query statement.
    fn get_statement(&self) -> Result<String, Thrown>;

    /// Returns the language set for this query.
    ///
    /// This will be one of the query language constants returned by
    /// `QueryManagerInterface::getSupportedQueryLanguages()`.
    ///
    /// Returns the query language.
    fn get_language(&self) -> Result<String, Thrown>;

    /// Fetches the path of the node representing this query.
    ///
    /// If this is a Query object that has been stored using
    /// `QueryInterface::storeAsNode()` (regardless of whether it has been
    /// saved yet) or retrieved using `QueryManagerInterface::getQuery()`),
    /// then this method returns the path of the `nt:query` node that stores
    /// the query.
    ///
    /// Returns path of the node representing this query.
    ///
    /// # Errors
    ///
    /// - `ItemNotFoundException`: if this query is not a stored query
    /// - `RepositoryException`: if another error occurs
    fn get_stored_query_path(&self) -> Result<Option<String>, Thrown>;

    /// Creates a node of type `nt:query` holding this query at `$absPath` and
    /// returns that node.
    ///
    /// This is a session-write method and therefore requires a
    /// `SessionInterface::save()` to dispatch the change.
    ///
    /// The `$absPath` provided must not have an index on its final element.
    /// If ordering is supported by the node type of the parent node then the
    /// new node is appended to the end of the child node list.
    ///
    /// - `abs_path`: absolute path the query should be stored at
    ///
    /// Returns the newly created node.
    ///
    /// # Errors
    ///
    /// - `ItemExistsException`: if an item at the specified path already
    ///   exists, same-name siblings are not allowed and this implementation
    ///   performs this validation immediately
    /// - `PathNotFoundException`: if the specified path implies intermediary
    ///   Nodes that do not exist or the last element of `relPath` has an
    ///   index, and this implementation performs this validation immediately
    /// - `ConstraintViolationException`: if a node type or
    ///   implementation-specific constraint is violated or if an attempt is
    ///   made to add a node as the child of a property and this
    ///   implementation performs this validation immediately
    /// - `VersionException`: if the node to which the new child is being
    ///   added is read-only due to a checked-in node and this implementation
    ///   performs this validation immediately
    /// - `LockException`: if a lock prevents the addition of the node and
    ///   this implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `UnsupportedRepositoryOperationException`: in a level 1
    ///   implementation
    /// - `RepositoryException`: if another error occurs or if the `absPath`
    ///   provided has an index on its final element
    fn store_as_node(&self, abs_path: &str) -> Result<Arc<dyn NodeInterface>, Thrown>;
}
