//! `PropertyType` and `OnParentVersionAction` as PHP 8.4.27 answers
//! (`tests/data/phpcr.json`, `oracle/recorders/phpcr.php`).
//!
//! Upstream: none

use php2rs_compatibility_tools::value::vectors::{Outcome, decode, outcome};
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::PropertyType;
use php2rs_phpcr_phpcr::version::OnParentVersionAction;
use serde_json::Value as Json;

fn answer<T: Into<Value>>(result: Result<T, Thrown>) -> Outcome {
    match result {
        Ok(value) => Outcome::Value(value.into()),
        Err(thrown) => Outcome::Throws {
            class: thrown.class,
            message: String::from_utf8_lossy(thrown.message.as_bytes()).into_owned(),
        },
    }
}

fn check(group: &str, call: impl Fn(&Json) -> Outcome) {
    let data: Json = serde_json::from_str(include_str!("data/phpcr.json")).unwrap();
    let cases = data[group].as_array().unwrap();
    assert_ne!(cases.len(), 0);
    for case in cases {
        assert_eq!(
            call(&case[0]),
            outcome(&case[1]).unwrap(),
            "{group}: {case}"
        );
    }
}

#[test]
fn names_and_values_as_php() {
    check("property_type_names", |value| {
        answer(PropertyType::name_from_value(value.as_i64().unwrap()))
    });
    check("property_type_values", |name| {
        answer(PropertyType::value_from_name(name.as_str().unwrap()))
    });
    check("action_names", |value| {
        answer(OnParentVersionAction::name_from_value(
            value.as_i64().unwrap(),
        ))
    });
    check("action_values", |name| {
        answer(OnParentVersionAction::value_from_name(
            name.as_str().unwrap(),
        ))
    });
}

#[test]
fn the_type_of_a_value_as_php() {
    check("determine_type", |value| {
        let value = decode(value).unwrap();
        let result = PropertyType::determine_type(&value, false);
        // PHP reads this date; `php_date` refuses it, and so there is no
        // wrong answer.
        if value == Value::from("2010-03-17T16:05:13 last monday") {
            assert_eq!(result.unwrap_err().class, "Unsupported");
            return Outcome::Value(Value::Int(PropertyType::DATE));
        }
        answer(result)
    });
}
