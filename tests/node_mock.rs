//! Upstream: phpcr/phpcr tests/PHPCR/Tests/NodeMock.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::mocks::MockNode;
use php2rs_phpcr_phpcr::node_value;

/// `$this->createMock(NodeMock::class)`.
pub fn node_mock() -> Value {
    node_value(Arc::new(MockNode::new()))
}
