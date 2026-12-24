//! `PHPCR\Query\QueryResultInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/QueryResultInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::NodeInterface;
use crate::iter::{Iter, NamedIter};
use crate::query::RowInterface;

/// A `QueryResult` object.
///
/// Returned by `Query->execute()`.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. `QueryResults` have to implement either `\RecursiveIterator` or
/// `\Iterator`. The iterator is equivalent to `getRows()` returning a list of
/// the rows. The iterator keys have no significant meaning. Note: We use
/// `getRows` and not `getNodes` as this is more generic. If you have a single
/// selector, you can either do foreach on `getNodes` or call `getNode` on the
/// rows.
pub trait QueryResultInterface: Any + fmt::Debug + Send + Sync {
    /// Returns an array of all the column names in the table view of this
    /// result set.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_column_names(&self) -> Result<Vec<String>, Thrown>;

    /// Returns an iterator over the Rows of the result table.
    ///
    /// The rows are returned according to the ordering specified in the
    /// query.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if this call is the second time either
    ///   `getRows()` or `getNodes()` has been called on the same
    ///   `QueryResult` object or if another error occurs
    fn get_rows(&self) -> Result<Iter<Arc<dyn RowInterface>>, Thrown>;

    /// Returns an iterator over all nodes that match the query.
    ///
    /// The nodes are returned according to the ordering specified in the
    /// query.
    ///
    /// - `prefetch`: Whether to prefetch or not. int < 0/true means all,
    ///   0/false means none, int > 0 means the prefetch chunk size or none
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if the query contains more than one selector,
    ///   if this call is the second time either `getRows()` or `getNodes()`
    ///   has been called on the same `QueryResult` object or if another error
    ///   occurs
    fn get_nodes(&self, prefetch: Prefetch) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;

    /// Returns an array of all the selector names that were used in the query
    /// that created this result.
    ///
    /// If the query did not have a selector name then an empty array is
    /// returned.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_selector_names(&self) -> Result<Vec<String>, Thrown>;

    /// `foreach` over the object: the rows.
    fn get_iterator(&self) -> Result<Iter<Arc<dyn RowInterface>>, Thrown>;
}

/// `$prefetch` of [`QueryResultInterface::get_nodes`] (`bool|int`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Prefetch {
    /// `false`: nodes are loaded one by one.
    #[default]
    None,
    /// `true`: all nodes are loaded at once.
    All,
    /// The number of nodes to load at once.
    Count(i64),
}
