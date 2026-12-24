//! Upstream: phpcr/phpcr tests/PHPCR/Tests/SimpleCredentialsTest.php

#![expect(non_snake_case, reason = "the tests keep the names of upstream")]

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::{CredentialsInterface, SimpleCredentials};

fn credentials() -> SimpleCredentials {
    SimpleCredentials::new("user", "password")
}

#[test]
fn testConstructor() {
    let credentials = credentials();
    let _: &dyn CredentialsInterface = &credentials;
}

#[test]
fn testGetters() {
    let credentials = credentials();
    assert_eq!(credentials.get_user_id(), "user");
    assert_eq!(credentials.get_password(), "password");
}

#[test]
fn testSetGetRemoveAttribute() {
    let mut credentials = credentials();
    let test = Value::from("test");
    credentials.set_attribute("name", test.clone()).unwrap();
    assert_eq!(credentials.get_attribute("name"), test);
    assert_eq!(credentials.get_attribute("notexisting"), Value::Null);

    credentials.remove_attribute("name");
    assert_eq!(credentials.get_attribute("name"), Value::Null);

    credentials.set_attribute("name", test.clone()).unwrap();
    assert_eq!(credentials.get_attribute("name"), test);

    credentials.set_attribute("name", Value::Null).unwrap();
    assert_eq!(credentials.get_attribute("name"), Value::Null);
}

#[test]
fn testSetAttributeInvalid() {
    let thrown = credentials()
        .set_attribute(None, Value::from("test"))
        .unwrap_err();
    assert_eq!(thrown.class, "InvalidArgumentException");
}

#[test]
fn testGetAttributeNames() {
    let mut credentials = credentials();
    credentials
        .set_attribute("other", Value::from("test"))
        .unwrap();
    assert_eq!(credentials.get_attribute_names(), ["other"]);
}

#[test]
fn the_password_is_not_in_the_debug_text() {
    assert!(!format!("{:?}", credentials()).contains("password"));
}
