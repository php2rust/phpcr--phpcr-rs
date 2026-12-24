//! `PHPCR\SimpleCredentials`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/SimpleCredentials.php

use std::fmt;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use crate::CredentialsInterface;

/// `SimpleCredentials` implements the `Credentials` interface and
/// represents simple user ID/password credentials.
#[derive(Clone, PartialEq)]
pub struct SimpleCredentials {
    user_id: String,
    password: String,
    attributes: PhpArray,
}

/// The password is not shown.
impl fmt::Debug for SimpleCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SimpleCredentials")
            .field("user_id", &self.user_id)
            .field("attributes", &self.attributes)
            .finish_non_exhaustive()
    }
}

impl SimpleCredentials {
    /// Creates a new object, given a user ID and password.
    pub fn new(user_id: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            password: password.into(),
            attributes: PhpArray::new(),
        }
    }

    /// Returns the user password.
    pub fn get_password(&self) -> &str {
        &self.password
    }

    /// Returns the user ID.
    pub fn get_user_id(&self) -> &str {
        &self.user_id
    }

    /// Stores an attribute in this credentials instance; a null value
    /// removes the attribute.
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if the name is null
    pub fn set_attribute<'a>(
        &mut self,
        name: impl Into<Option<&'a str>>,
        value: Value,
    ) -> Result<(), Thrown> {
        let Some(name) = name.into() else {
            return Err(Thrown::new(
                "InvalidArgumentException",
                "$name cannot be null",
                1_212_580_046,
            ));
        };
        if value == Value::Null {
            self.remove_attribute(name);
        } else {
            self.attributes.insert(name, value);
        }
        Ok(())
    }

    /// Returns the value of the named attribute, or null if no attribute
    /// of the given name exists.
    pub fn get_attribute(&self, name: &str) -> Value {
        self.attributes
            .get(&Key::from(name))
            .cloned()
            .unwrap_or_default()
    }

    /// Removes the named attribute from this credentials instance.
    pub fn remove_attribute(&mut self, name: &str) {
        self.attributes.remove(&Key::from(name));
    }

    /// Returns the names of the attributes available to this credentials
    /// instance.
    pub fn get_attribute_names(&self) -> Vec<String> {
        self.attributes
            .iter()
            .map(|(name, _)| String::from_utf8_lossy(&name.bytes()).into_owned())
            .collect()
    }
}

impl CredentialsInterface for SimpleCredentials {}
