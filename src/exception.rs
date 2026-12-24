//! The exception classes: what `new`, `throw` and `catch` do with them.
//!
//! An exception is a `php_value::Thrown`, which has the name of its class.
//! Each PHPCR exception class is a type here that implements
//! [`ExceptionClass`]. `catch (RepositoryException $e)` is
//! `RepositoryException::is_class_of(&thrown)`, which is also true for the
//! subclasses, and for the classes of other packages that call
//! [`register`].
//!
//! Upstream: none

use std::sync::RwLock;

use php2rs_compatibility_tools::value::{PhpString, Thrown};

use crate::poison::IgnorePoison;

/// A PHP exception class.
pub trait ExceptionClass {
    /// The class name.
    const CLASS: &str;
    /// The name of the parent class.
    const PARENT: &str;

    /// `new X($message)`.
    fn thrown(message: impl Into<PhpString>) -> Thrown {
        Thrown::new(Self::CLASS, message, 0)
    }

    /// `new X($message, $code, $previous)`.
    fn thrown_from(message: impl Into<PhpString>, code: i64, previous: Option<Thrown>) -> Thrown {
        let mut thrown = Thrown::new(Self::CLASS, message, code);
        thrown.previous = previous.map(Box::new);
        thrown
    }

    /// `$thrown instanceof X`: the class or one of its subclasses.
    fn is_class_of(thrown: &Thrown) -> bool {
        is_a(&thrown.class, Self::CLASS)
    }
}

/// The exception classes of PHPCR and PHP that extend another one, with
/// their parents.
const PARENTS: &[(&str, &str)] = &[
    (
        "PHPCR\\AccessDeniedException",
        "PHPCR\\Security\\AccessControlException",
    ),
    ("PHPCR\\ConfigurationException", "InvalidArgumentException"),
    (
        "PHPCR\\InvalidItemStateException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\InvalidLifecycleTransitionException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\InvalidSerializedDataException",
        "PHPCR\\RepositoryException",
    ),
    ("PHPCR\\ItemExistsException", "PHPCR\\RepositoryException"),
    ("PHPCR\\ItemNotFoundException", "PHPCR\\RepositoryException"),
    ("PHPCR\\Lock\\LockException", "PHPCR\\RepositoryException"),
    ("PHPCR\\LoginException", "PHPCR\\RepositoryException"),
    ("PHPCR\\MergeException", "PHPCR\\RepositoryException"),
    ("PHPCR\\NamespaceException", "PHPCR\\RepositoryException"),
    (
        "PHPCR\\NoSuchWorkspaceException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\NodeType\\ConstraintViolationException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\NodeType\\InvalidNodeTypeDefinitionException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\NodeType\\NoSuchNodeTypeException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\NodeType\\NodeTypeExistsException",
        "PHPCR\\RepositoryException",
    ),
    ("PHPCR\\PathNotFoundException", "PHPCR\\RepositoryException"),
    (
        "PHPCR\\Query\\InvalidQueryException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\ReferentialIntegrityException",
        "PHPCR\\RepositoryException",
    ),
    ("PHPCR\\RepositoryException", "RuntimeException"),
    (
        "PHPCR\\Security\\AccessControlException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\Transaction\\RollbackException",
        "PHPCR\\RepositoryException",
    ),
    (
        "PHPCR\\UnsupportedRepositoryOperationException",
        "PHPCR\\RepositoryException",
    ),
    ("PHPCR\\ValueFormatException", "PHPCR\\RepositoryException"),
    (
        "PHPCR\\Version\\ActivityViolationException",
        "PHPCR\\Version\\VersionException",
    ),
    (
        "PHPCR\\Version\\LabelExistsVersionException",
        "PHPCR\\Version\\VersionException",
    ),
    (
        "PHPCR\\Version\\VersionException",
        "PHPCR\\RepositoryException",
    ),
    ("RuntimeException", "Exception"),
    ("OutOfBoundsException", "RuntimeException"),
    ("OutOfRangeException", "LogicException"),
    ("UnexpectedValueException", "RuntimeException"),
    ("LogicException", "Exception"),
    ("BadFunctionCallException", "LogicException"),
    ("BadMethodCallException", "BadFunctionCallException"),
    ("DomainException", "LogicException"),
    ("InvalidArgumentException", "LogicException"),
    ("LengthException", "LogicException"),
    ("Exception", "Throwable"),
    ("Error", "Throwable"),
    ("TypeError", "Error"),
    ("ValueError", "Error"),
];

/// The classes other packages registered, with their parents.
static REGISTERED: RwLock<Vec<(String, String)>> = RwLock::new(Vec::new());

/// Declares that the exception class `class` extends `parent`, so that
/// [`is_a`] knows it. A second call for the same class changes nothing.
pub fn register(class: &str, parent: &str) {
    if parent_of(class).is_some() {
        return;
    }
    REGISTERED
        .write()
        .ignore_poison()
        .push((class.to_owned(), parent.to_owned()));
}

fn parent_of(class: &str) -> Option<String> {
    if let Some((_, parent)) = PARENTS.iter().find(|(c, _)| c.eq_ignore_ascii_case(class)) {
        return Some((*parent).to_owned());
    }
    REGISTERED
        .read()
        .ignore_poison()
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(class))
        .map(|(_, parent)| parent.clone())
}

/// `is_a($class, $parent, true)` for exception classes.
pub fn is_a(class: &str, parent: &str) -> bool {
    if class.eq_ignore_ascii_case(parent) {
        return true;
    }
    let mut current = parent_of(class);
    while let Some(name) = current {
        if name.eq_ignore_ascii_case(parent) {
            return true;
        }
        current = parent_of(&name);
    }
    false
}
