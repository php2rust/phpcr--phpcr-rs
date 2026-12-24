//! `var_export()`, for the messages of
//! [`PropertyType::determine_type`](crate::PropertyType::determine_type)
//! and of the packages that use this one.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::numeric::var_export_float;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `var_export($value, true)`.
pub fn var_export(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    write_value(&mut out, value, 0);
    out
}

fn write_value(out: &mut Vec<u8>, value: &Value, indent: usize) {
    match value {
        // A resource has no form in PHP code.
        Value::Null | Value::Resource(_) => out.extend(b"NULL"),
        Value::Bool(value) => out.extend(value.to_string().bytes()),
        // `-9223372036854775808` is not an integer literal in PHP.
        Value::Int(i64::MIN) => out.extend(b"-9223372036854775807-1"),
        Value::Int(value) => out.extend(value.to_string().bytes()),
        Value::Float(value) => out.extend(var_export_float(*value).bytes()),
        Value::String(text) => write_string(out, text.as_bytes()),
        Value::Array(array) => {
            out.extend(b"array (\n");
            write_entries(out, array, indent);
            pad(out, indent);
            out.push(b')');
        }
        Value::Object(object) if object.class() == "stdClass" => {
            out.extend(b"(object) array(\n");
            write_entries(out, &object.properties(), indent);
            pad(out, indent);
            out.push(b')');
        }
        Value::Object(object) => {
            out.extend(format!("\\{}::__set_state(array(\n", object.class()).bytes());
            write_entries(out, &object.properties(), indent);
            pad(out, indent);
            out.extend(b"))");
        }
    }
}

fn write_entries(out: &mut Vec<u8>, array: &PhpArray, indent: usize) {
    for (key, value) in array.iter() {
        pad(out, indent + 2);
        match key {
            Key::Int(index) => out.extend(index.to_string().bytes()),
            Key::Str(name) => write_string(out, name.as_bytes()),
        }
        out.extend(b" => ");
        if matches!(value, Value::Array(_) | Value::Object(_)) {
            out.push(b'\n');
            pad(out, indent + 2);
        }
        write_value(out, value, indent + 2);
        out.extend(b",\n");
    }
}

fn pad(out: &mut Vec<u8>, indent: usize) {
    out.resize(out.len() + indent, b' ');
}

fn write_string(out: &mut Vec<u8>, text: &[u8]) {
    out.push(b'\'');
    for &byte in text {
        match byte {
            b'\'' | b'\\' => out.extend([b'\\', byte]),
            0 => out.extend(b"' . \"\\0\" . '"),
            _ => out.push(byte),
        }
    }
    out.push(b'\'');
}
