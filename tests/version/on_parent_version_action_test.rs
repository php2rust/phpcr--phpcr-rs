//! Upstream: phpcr/phpcr tests/PHPCR/Tests/Version/OnParentVersionActionTest.php

#![expect(non_snake_case, reason = "the tests keep the names of upstream")]

use php2rs_phpcr_phpcr::version::OnParentVersionAction;

const TYPES: [(&str, i64); 6] = [
    ("COPY", 1),
    ("VERSION", 2),
    ("INITIALIZE", 3),
    ("COMPUTE", 4),
    ("IGNORE", 5),
    ("ABORT", 6),
];

#[test]
fn testNameFromValue() {
    for (name, value) in TYPES {
        assert_eq!(OnParentVersionAction::name_from_value(value).unwrap(), name);
    }
}

#[test]
fn testNameFromValueInvalid() {
    let thrown = OnParentVersionAction::name_from_value(-1).unwrap_err();
    assert_eq!(thrown.class, "InvalidArgumentException");
}

#[test]
fn testValueFromName() {
    for (name, value) in TYPES {
        assert_eq!(OnParentVersionAction::value_from_name(name).unwrap(), value);
    }
}

#[test]
fn testValueFromNameInvalid() {
    let thrown = OnParentVersionAction::value_from_name("something").unwrap_err();
    assert_eq!(thrown.class, "InvalidArgumentException");
}
