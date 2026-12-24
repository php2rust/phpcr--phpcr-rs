//! Upstream: phpcr/phpcr tests/PHPCR/Tests/PropertyTypeTest.php

#![expect(non_snake_case, reason = "the tests keep the names of upstream")]

use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::stream::temp_stream;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_phpcr_phpcr::{ExceptionClass, PropertyType, ValueFormatException};

use crate::node_mock::node_mock;
use crate::property_mock::property_mock;

const NAMES: [(i64, &str); 13] = [
    (PropertyType::UNDEFINED, "undefined"),
    (PropertyType::STRING, "String"),
    (PropertyType::BINARY, "Binary"),
    (PropertyType::LONG, "Long"),
    (PropertyType::DOUBLE, "Double"),
    (PropertyType::DATE, "Date"),
    (PropertyType::BOOLEAN, "Boolean"),
    (PropertyType::NAME, "Name"),
    (PropertyType::PATH, "Path"),
    (PropertyType::REFERENCE, "Reference"),
    (PropertyType::WEAKREFERENCE, "WeakReference"),
    (PropertyType::URI, "URI"),
    (PropertyType::DECIMAL, "Decimal"),
];

#[test]
fn testNameFromValue() {
    for (value, name) in NAMES {
        assert_eq!(PropertyType::name_from_value(value).unwrap(), name);
    }
}

#[test]
fn testNameFromValueInvalid() {
    let thrown = PropertyType::name_from_value(-1).unwrap_err();
    assert_eq!(thrown.class, "InvalidArgumentException");
}

#[test]
fn testValueFromName() {
    for (value, name) in NAMES {
        assert_eq!(PropertyType::value_from_name(name).unwrap(), value);
    }
}

#[test]
fn testValueFromNameInvalid() {
    let thrown = PropertyType::value_from_name("Notexisting").unwrap_err();
    assert_eq!(thrown.class, "InvalidArgumentException");
}

#[test]
#[expect(clippy::approx_constant, reason = "the number of the upstream test")]
fn testDetermineType() {
    let now = DateTime::object(DateTimeImmutable::now(date_default_timezone_get()));
    let values = [
        (Value::from("test"), PropertyType::STRING),
        (Value::Resource(temp_stream(b"")), PropertyType::BINARY),
        (Value::Int(123), PropertyType::LONG),
        (Value::Float(3.14), PropertyType::DOUBLE),
        (Value::from("2010-03-17T16:05:13"), PropertyType::DATE),
        (Value::from("2010-03-17T16:05:13.123"), PropertyType::DATE),
        (Value::from("2010-03-17T16:05:13+02:00"), PropertyType::DATE),
        (
            Value::from("2010-03-17T16:05:13 but this is not date"),
            PropertyType::STRING,
        ),
        (now, PropertyType::DATE),
        (Value::Bool(true), PropertyType::BOOLEAN),
        (Value::Bool(false), PropertyType::BOOLEAN),
        // NAME is never found, its just a string
        (property_mock(PropertyType::BINARY), PropertyType::BINARY),
        (node_mock(), PropertyType::REFERENCE),
        // URI is never found, its just a string
        // DECIMAL is never found, its just a string
    ];
    for (value, expected) in values {
        assert_eq!(
            PropertyType::determine_type(&value, false).unwrap(),
            expected,
            "{value:?}"
        );
    }
}

#[test]
fn testDetermineTypeObject() {
    let this = Value::new_object(GenericObject::new(
        "PHPCR\\Tests\\PropertyTypeTest",
        PhpArray::new(),
    ));
    let thrown = PropertyType::determine_type(&this, false).unwrap_err();
    assert_eq!(thrown.class, ValueFormatException::CLASS);
}

#[test]
fn testDetermineTypeNull() {
    let thrown = PropertyType::determine_type(&Value::Null, false).unwrap_err();
    assert_eq!(thrown.class, ValueFormatException::CLASS);
}
