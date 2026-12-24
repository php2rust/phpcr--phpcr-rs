//! An item: a node or a property.
//!
//! Upstream: none

use std::sync::Arc;

use crate::{ItemInterface, NodeInterface, PropertyInterface};

/// An `ItemInterface` object. JCR has two kinds of items, and PHP code
/// finds which one it has with `instanceof`.
#[derive(Debug, Clone)]
pub enum Item {
    /// A node.
    Node(Arc<dyn NodeInterface>),
    /// A property.
    Property(Arc<dyn PropertyInterface>),
}

impl Item {
    /// The methods both kinds have.
    pub fn as_item(&self) -> &dyn ItemInterface {
        match self {
            Self::Node(node) => node.as_ref(),
            Self::Property(property) => property.as_ref(),
        }
    }

    /// The node, when the item is one.
    pub const fn as_node(&self) -> Option<&Arc<dyn NodeInterface>> {
        match self {
            Self::Node(node) => Some(node),
            Self::Property(_) => None,
        }
    }

    /// The property, when the item is one.
    pub const fn as_property(&self) -> Option<&Arc<dyn PropertyInterface>> {
        match self {
            Self::Property(property) => Some(property),
            Self::Node(_) => None,
        }
    }

    /// `===`: whether both are the same object.
    pub fn same_object(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Node(a), Self::Node(b)) => Arc::ptr_eq(a, b),
            (Self::Property(a), Self::Property(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl From<Arc<dyn NodeInterface>> for Item {
    fn from(node: Arc<dyn NodeInterface>) -> Self {
        Self::Node(node)
    }
}

impl From<Arc<dyn PropertyInterface>> for Item {
    fn from(property: Arc<dyn PropertyInterface>) -> Self {
        Self::Property(property)
    }
}
