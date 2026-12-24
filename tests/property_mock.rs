//! Upstream: phpcr/phpcr tests/PHPCR/Tests/PropertyMock.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::mocks::MockProperty;
use php2rs_phpcr_phpcr::property_value;

/// `$this->createMock(PropertyMock::class)`, whose `getType()` is called
/// once and gives `property_type`.
pub fn property_mock(property_type: i64) -> Value {
    let mut property = MockProperty::new();
    property
        .expect_get_type()
        .once()
        .returning(move || Ok(property_type));
    property_value(Arc::new(property))
}
