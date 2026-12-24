//! Nodes and properties as PHP values: the value of a property can be a
//! node (a reference) or another property.
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};

use crate::{NodeInterface, PropertyInterface};

#[derive(Debug)]
struct NodeObject(Arc<dyn NodeInterface>);

impl PhpObject for NodeObject {
    fn class(&self) -> &str {
        self.0.class()
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        instance_of(class, "PHPCR\\NodeInterface")
    }
}

#[derive(Debug)]
struct PropertyObject(Arc<dyn PropertyInterface>);

impl PhpObject for PropertyObject {
    fn class(&self) -> &str {
        self.0.class()
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        instance_of(class, "PHPCR\\PropertyInterface")
    }
}

fn instance_of(class: &str, interface: &str) -> bool {
    [interface, "PHPCR\\ItemInterface", "Traversable"]
        .iter()
        .any(|name| name.eq_ignore_ascii_case(class))
}

/// The node as a PHP value.
pub fn node_value(node: Arc<dyn NodeInterface>) -> Value {
    Value::new_object(NodeObject(node))
}

/// The property as a PHP value.
pub fn property_value(property: Arc<dyn PropertyInterface>) -> Value {
    Value::new_object(PropertyObject(property))
}

/// The node that [`node_value`] made `value` from.
pub fn node_of(value: &Value) -> Option<&Arc<dyn NodeInterface>> {
    match value {
        Value::Object(object) => object.downcast_ref::<NodeObject>().map(|node| &node.0),
        _ => None,
    }
}

/// The property that [`property_value`] made `value` from.
pub fn property_of(value: &Value) -> Option<&Arc<dyn PropertyInterface>> {
    match value {
        Value::Object(object) => object
            .downcast_ref::<PropertyObject>()
            .map(|property| &property.0),
        _ => None,
    }
}
