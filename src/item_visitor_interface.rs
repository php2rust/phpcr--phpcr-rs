//! `PHPCR\ItemVisitorInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/ItemVisitorInterface.php

use std::fmt;

use php2rs_compatibility_tools::value::Thrown;

use crate::item::Item;

/// Interface to define a visitor on an item.
///
/// This interface defines two signatures of the visit method; one taking a
/// Node, the other a Property. When an object implementing this interface is
/// passed to `Item->accept(ItemVisitor)` the appropriate visit method is
/// automatically called, depending on whether the Item in question is a Node
/// or a Property. Different implementations of this interface can be written
/// for different purposes. It is, for example, possible for the visit(Node)
/// method to call accept on the children of the passed node and thus recurse
/// through the tree performing some operation on each Item.
///
/// A visitor can borrow what it writes to: it lives as long as the visit.
pub trait ItemVisitorInterface: fmt::Debug {
    /// This method is called when the `ItemVisitor` is passed to the accept
    /// method of a Node or Property.
    ///
    /// If this method throws an exception the visiting process is aborted.
    ///
    /// PHPCR Note: you need to distinguish between Node and Property objects
    /// being visited in your implementation.
    ///
    /// - `item`: a node or property accepting this visitor
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn visit(&mut self, item: &Item) -> Result<(), Thrown>;
}
