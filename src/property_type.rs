//! `PHPCR\PropertyType`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/PropertyType.php

use php2rs_compatibility_tools::date::DateTimeImmutable as PhpDate;
use php2rs_compatibility_tools::value::stream::is_resource;
use php2rs_compatibility_tools::value::{PhpObject, Thrown, Value};

use crate::exception::ExceptionClass;
use crate::php::var_export;
use crate::{ValueFormatException, node_of, property_of};

/// The property types supported by the JCR standard, with their names.
#[derive(Debug)]
pub struct PropertyType;

const TYPES: [(i64, &str); 13] = [
    (PropertyType::UNDEFINED, PropertyType::TYPENAME_UNDEFINED),
    (PropertyType::STRING, PropertyType::TYPENAME_STRING),
    (PropertyType::BINARY, PropertyType::TYPENAME_BINARY),
    (PropertyType::LONG, PropertyType::TYPENAME_LONG),
    (PropertyType::DOUBLE, PropertyType::TYPENAME_DOUBLE),
    (PropertyType::DATE, PropertyType::TYPENAME_DATE),
    (PropertyType::BOOLEAN, PropertyType::TYPENAME_BOOLEAN),
    (PropertyType::NAME, PropertyType::TYPENAME_NAME),
    (PropertyType::PATH, PropertyType::TYPENAME_PATH),
    (PropertyType::REFERENCE, PropertyType::TYPENAME_REFERENCE),
    (
        PropertyType::WEAKREFERENCE,
        PropertyType::TYPENAME_WEAKREFERENCE,
    ),
    (PropertyType::URI, PropertyType::TYPENAME_URI),
    (PropertyType::DECIMAL, PropertyType::TYPENAME_DECIMAL),
];

impl PropertyType {
    /// This constant can be used within a property definition to specify that
    /// the property in question may be of any type. However, it cannot be the
    /// actual type of any property instance. For example, it will never be
    /// returned by Property#`getType` and it cannot be assigned as the type
    /// when creating a new property.
    pub const UNDEFINED: i64 = 0;

    /// The STRING property type is used to store strings.
    pub const STRING: i64 = 1;

    /// BINARY properties are used to store binary data.
    pub const BINARY: i64 = 2;

    /// The LONG property type is used to store integers.
    pub const LONG: i64 = 3;

    /// The DOUBLE property type is used to store floating point numbers.
    pub const DOUBLE: i64 = 4;

    /// The DATE property type is used to store time and date information.
    pub const DATE: i64 = 5;

    /// The BOOLEAN property type is used to store boolean values.
    pub const BOOLEAN: i64 = 6;

    /// A NAME is a pairing of a namespace and a local name. When read, the
    /// namespace is mapped to the current prefix.
    pub const NAME: i64 = 7;

    /// A PATH property is an ordered list of path elements. A path element is a
    /// NAME with an optional index. When read, the NAMEs within the path are
    /// mapped to their current prefix. A path may be absolute or relative.
    pub const PATH: i64 = 8;

    /// A REFERENCE property stores the identifier of a referenceable node (one
    /// having type mix:referenceable), which must exist within the same
    /// workspace or session as the REFERENCE property. A REFERENCE property
    /// enforces this referential integrity by preventing the removal of its
    /// target node.
    pub const REFERENCE: i64 = 9;

    /// A WEAKREFERENCE property stores the identifier of a referenceable node
    /// (one having type mix:referenceable). A WEAKREFERENCE property does not
    /// enforce referential integrity.
    pub const WEAKREFERENCE: i64 = 10;

    /// A URI property is identical to STRING property except that it only
    /// accepts values that conform to the syntax of a URI-reference as defined
    /// in RFC 3986.
    pub const URI: i64 = 11;

    /// The DECIMAL property type is used to store precise decimal numbers.
    pub const DECIMAL: i64 = 12;

    /// String constant for type name as used in serialization.
    pub const TYPENAME_UNDEFINED: &str = "undefined";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_STRING: &str = "String";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_BINARY: &str = "Binary";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_LONG: &str = "Long";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_DOUBLE: &str = "Double";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_DATE: &str = "Date";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_BOOLEAN: &str = "Boolean";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_NAME: &str = "Name";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_PATH: &str = "Path";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_REFERENCE: &str = "Reference";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_WEAKREFERENCE: &str = "WeakReference";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_URI: &str = "URI";

    /// String constant for type name as used in serialization.
    pub const TYPENAME_DECIMAL: &str = "Decimal";

    /// Returns the name of the specified type, as used in serialization.
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if type is not a valid property type
    pub fn name_from_value(property_type: i64) -> Result<&'static str, Thrown> {
        TYPES
            .iter()
            .find(|(value, _)| *value == property_type)
            .map(|(_, name)| *name)
            .ok_or_else(|| invalid_argument(format!("Unknown type ({property_type}) given.")))
    }

    /// Returns the numeric constant value of the type with the specified
    /// name, in any case.
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if name is not a valid property type
    ///   name
    pub fn value_from_name(name: &str) -> Result<i64, Thrown> {
        TYPES
            .iter()
            .find(|(_, type_name)| type_name.eq_ignore_ascii_case(name))
            .map(|(value, _)| *value)
            .ok_or_else(|| invalid_argument(format!("Unknown type name ({name}) given.")))
    }

    /// Determines the property type that fits `value`.
    ///
    /// A name, a path, a URI and a decimal are strings in PHP: give the type
    /// explicitly if you need one of them. With `weak`, a node is a weak
    /// reference.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if the type cannot be determined
    /// - class `Unsupported`: for a date text that `php_date` does not support
    pub fn determine_type(value: &Value, weak: bool) -> Result<i64, Thrown> {
        match value {
            Value::String(text) => Ok(if is_date(text.as_bytes())? {
                Self::DATE
            } else {
                Self::STRING
            }),
            Value::Int(_) => Ok(Self::LONG),
            Value::Float(_) => Ok(Self::DOUBLE),
            Value::Bool(_) => Ok(Self::BOOLEAN),
            _ if is_resource(value) => Ok(Self::BINARY),
            Value::Object(object) => {
                if is_date_time(object.as_ref()) {
                    return Ok(Self::DATE);
                }
                if node_of(value).is_some() {
                    return Ok(if weak {
                        Self::WEAKREFERENCE
                    } else {
                        Self::REFERENCE
                    });
                }
                if let Some(property) = property_of(value) {
                    return property.get_type();
                }
                Err(ValueFormatException::thrown(format!(
                    "Object values must implement PHPCR\\NodeInterface, PHPCR\\PropertyInterface or be \\DateTime, supplied argument is of class: {}",
                    object.class()
                )))
            }
            _ => {
                let mut message = b"Can not determine type of property with value \"".to_vec();
                message.extend(var_export(value));
                message.push(b'"');
                Err(ValueFormatException::thrown(message))
            }
        }
    }
}

fn invalid_argument(message: String) -> Thrown {
    Thrown::new("InvalidArgumentException", message, 0)
}

/// `$value instanceof \DateTime`.
fn is_date_time(object: &dyn PhpObject) -> bool {
    object.class().eq_ignore_ascii_case("DateTime") || object.instance_of("DateTime")
}

/// Whether `text` is a JCR formatted date (`sYYYY-MM-DDThh:mm:ss.sssTZD`)
/// that `new \DateTime($text)` reads.
///
/// # Errors
///
/// Class `Unsupported`: `php_date` does not know whether PHP reads the text.
fn is_date(text: &[u8]) -> Result<bool, Thrown> {
    // The sign of the year and white space at the end do not
    // change whether PHP can read the date.
    let unsigned = text
        .strip_prefix(b"+")
        .or_else(|| text.strip_prefix(b"-"))
        .unwrap_or(text)
        .trim_ascii_end();
    if !starts_as_jcr_date(unsigned) {
        return Ok(false);
    }
    // PHP reads the month `00` and the day `00`, but no month after 12 and
    // no day after 31.
    if &unsigned[5..7] > b"12" || &unsigned[8..10] > b"31" {
        return Ok(false);
    }
    let Ok(text) = str::from_utf8(unsigned) else {
        return Ok(false);
    };
    // The only characters outside ASCII that PHP reads in a date are these
    // two spaces.
    let text = text.replace(['\u{a0}', '\u{202f}'], " ");
    if !text.is_ascii() {
        return Ok(false);
    }
    match PhpDate::new(&text, None) {
        Ok(_) => Ok(true),
        Err(error) if error.class() == "Unsupported" => {
            Err(Thrown::new("Unsupported", error.to_string(), 0))
        }
        Err(_) => Ok(false),
    }
}

/// `/^(\d{4})-(\d{2})-(\d{2})T([01][0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9])/`,
/// for the text after the sign.
fn starts_as_jcr_date(text: &[u8]) -> bool {
    let Some(text) = text.first_chunk::<19>() else {
        return false;
    };
    let form = b"dddd-dd-ddTdd:dd:dd";
    text.iter().zip(form).all(|(byte, form)| match form {
        b'd' => byte.is_ascii_digit(),
        _ => byte == form,
    }) && (matches!(text[11], b'0' | b'1') || (text[11] == b'2' && text[12] <= b'3'))
        && text[14] <= b'5'
        && text[17] <= b'5'
}
