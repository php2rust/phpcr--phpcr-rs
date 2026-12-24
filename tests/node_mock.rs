//! Upstream: phpcr/phpcr tests/PHPCR/Tests/NodeMock.php

use std::sync::Arc;

use php_value::Value;
use php2rust_phpcr::mocks::MockNode;
use php2rust_phpcr::node_value;

/// `$this->createMock(NodeMock::class)`.
pub fn node_mock() -> Value {
    node_value(Arc::new(MockNode::new()))
}
