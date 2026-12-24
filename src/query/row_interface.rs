//! `PHPCR\Query\RowInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Query/RowInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use crate::NodeInterface;
use crate::iter::NamedIter;

/// A row in the query result table.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. Rows have to implement either `\RecursiveIterator` or
/// `\Iterator`. The iterator is similar to `getValues()` with keys being the
/// column names and the values the corresponding entry in that column for
/// this row.
pub trait RowInterface: Any + fmt::Debug + Send + Sync {
    /// Returns an array of all the values in the same order as the column
    /// names returned by `QueryResultInterface::getColumnNames()`.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_values(&self) -> Result<PhpArray, Thrown>;

    /// Returns the value of the indicated column in this Row.
    ///
    /// - `column_name`: name of query result table column
    ///
    /// Returns the value of the given column of the current result row.
    ///
    /// # Errors
    ///
    /// - `ItemNotFoundException`: if `columnName` s not among the column
    ///   names of the query result table
    /// - `RepositoryException`: if another error occurs
    fn get_value(&self, column_name: &str) -> Result<Value, Thrown>;

    /// Returns the Node corresponding to this Row and the specified selector,
    /// if given.
    ///
    /// - `selector_name`: the selector identifying a node within the current
    ///   result row
    ///
    /// Returns the result node or null on incomplete outer joins.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if `selectorName` is not the alias of a
    ///   selector in this query or if another error occurs
    fn get_node(
        &self,
        selector_name: Option<&str>,
    ) -> Result<Option<Arc<dyn NodeInterface>>, Thrown>;

    /// Get the path of a node identified by a selector.
    ///
    /// Equivalent to `$row->getNode($selectorName)->getPath()`. However, some
    /// implementations may be able gain efficiency by not resolving the
    /// actual Node.
    ///
    /// - `selector_name`: the selector identifying a node within the current
    ///   result row
    ///
    /// Returns the path representing the node identified by the given
    /// selector or null on incomplete outer joins.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if `selectorName` is not the alias of a
    ///   selector in this query or if another error occurs
    fn get_path(&self, selector_name: Option<&str>) -> Result<Option<String>, Thrown>;

    /// Returns the full text search score for this row associated with the
    /// specified selector.
    ///
    /// This corresponds to the score of a particular node.
    ///
    /// - If no `selectorName` is given, the default selector is used.
    /// - If no `FullTextSearchScore` AQM object is associated with the
    ///   selector `selectorName`, this method will still return a value.
    ///   However, in that case the returned value may not be meaningful or
    ///   may simply reflect the minimum possible relevance level (for
    ///   example, in some systems this might be a score of 0).
    ///
    /// Note, in JCR-SQL2 a `FullTextSearchScore` AQM object is represented by
    /// a `SCORE()` function. In JCR-JQOM it is represented by a PHP object of
    /// type `\PHPCR\Query\QOM\FullTextSearchScoreInterface`.
    ///
    /// - `selector_name`: the selector identifying a node within the current
    ///   result row
    ///
    /// Returns the full text search score for this row.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if `selectorName` is not the alias of a
    ///   selector in this query or (in case of no given `selectorName`) if
    ///   this query has more than one selector (and therefore, this Row
    ///   corresponds to more than one Node) or if another error occurs
    fn get_score(&self, selector_name: Option<&str>) -> Result<f64, Thrown>;

    /// `foreach` over the object: the values, by column name.
    fn get_iterator(&self) -> Result<NamedIter<Value>, Thrown>;
}
