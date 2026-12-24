//! `PHPCR\Query\QueryManagerInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QueryManagerInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::NodeInterface;
use crate::query::QueryInterface;
use crate::query::qom::QueryObjectModelFactoryInterface;

/// This interface encapsulates methods for the management of search queries.
///
/// Provides methods for the creation and retrieval of search queries.
pub trait QueryManagerInterface: Any + fmt::Debug + Send + Sync {
    /// Creates a new query by specifying the query statement itself and the
    /// language in which the query is stated.
    ///
    /// The `$language` must be a string from among those returned by
    /// `QueryManagerInterface::getSupportedQueryLanguages()`.
    ///
    /// - `statement`: the query statement to be executed
    /// - `language`: the language of the query to be created
    ///
    /// Returns a Query object.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if the query statement is syntactically
    ///   invalid or the specified language is not supported
    /// - `RepositoryException`: if another error occurs
    fn create_query(
        &self,
        statement: &str,
        language: &str,
    ) -> Result<Arc<dyn QueryInterface>, Thrown>;

    /// Returns a `QueryObjectModelFactory` with which a JCR-JQOM query can be
    /// built programmatically.
    ///
    /// Returns a `QueryObjectModelFactory` object.
    fn get_qom_factory(&self) -> Result<Arc<dyn QueryObjectModelFactoryInterface>, Thrown>;

    /// Retrieves an existing persistent query.
    ///
    /// Persistent queries are created by first using
    /// `QueryManagerInterface::createQuery()` to create a Query object and
    /// then calling `QueryInterface::save()` to persist the query to a
    /// location in the workspace.
    ///
    /// - `node`: a persisted query (that is, a node of type `nt:query`)
    ///
    /// Returns a Query object.
    ///
    /// # Errors
    ///
    /// - `InvalidQueryException`: if node is not a valid persisted query
    ///   (that is, a node of type `nt:query`)
    /// - `RepositoryException`: if another error occurs
    fn get_query(&self, node: &Arc<dyn NodeInterface>) -> Result<Arc<dyn QueryInterface>, Thrown>;

    /// Returns an array of strings representing all query languages supported
    /// by this repository.
    ///
    /// This set must include at least the strings represented by the
    /// constants `QueryInterface::JCR_SQL2` and `QueryInterface::JCR_JQOM`.
    /// An implementation may also support other languages including the
    /// deprecated languages of JCR 1.0: `QueryInterface::XPATH` and
    /// `QueryInterface::SQL`.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_supported_query_languages(&self) -> Result<Vec<String>, Thrown>;
}
