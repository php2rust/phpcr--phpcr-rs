//! `PHPCR\NamespaceRegistryInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NamespaceRegistryInterface.php

use std::any::Any;
use std::fmt;

use php2rs_compatibility_tools::value::Thrown;

use crate::iter::NamedIter;

/// A constant for the predefined namespace prefix "jcr".
pub const PREFIX_JCR: &str = "jcr";

/// A constant for the predefined namespace prefix "nt".
pub const PREFIX_NT: &str = "nt";

/// A constant for the predefined namespace prefix "sv".
pub const PREFIX_SV: &str = "sv";

/// A constant for the predefined namespace prefix "mix".
pub const PREFIX_MIX: &str = "mix";

/// A constant for the predefined namespace prefix "xml".
pub const PREFIX_XML: &str = "xml";

/// A constant for the predefined namespace prefix "" (the empty prefix).
pub const PREFIX_EMPTY: &str = "";

/// A constant for the predefined namespace mapped by default to the prefix
/// "jcr".
pub const NAMESPACE_JCR: &str = "http://www.jcp.org/jcr/1.0";

/// A constant for the predefined namespace mapped by default to the prefix
/// "nt".
pub const NAMESPACE_NT: &str = "http://www.jcp.org/jcr/nt/1.0";

/// A constant for the predefined namespace mapped by default to the prefix
/// "sv".
pub const NAMESPACE_SV: &str = "http://www.jcp.org/jcr/sv/1.0";

/// A constant for the predefined namespace mapped by default to the prefix
/// "mix".
pub const NAMESPACE_MIX: &str = "http://www.jcp.org/jcr/mix/1.0";

/// A constant for the predefined namespace mapped by default to the prefix
/// "xml".
pub const NAMESPACE_XML: &str = "http://www.w3.org/XML/1998/namespace";

/// A constant for the predefined namespace mapped by default to the prefix ""
/// (the empty prefix).
pub const NAMESPACE_EMPTY: &str = "";

/// Defines an interface to implement a single namespace registry.
///
/// Each repository has a single, persistent namespace registry represented by
/// the `NamespaceRegistry` object, accessed via
/// `WorkspaceInterface::getNamespaceRegistry()`. The namespace registry
/// contains the default prefixes of the registered namespaces. The namespace
/// registry may contain namespaces that are not used in repository content,
/// and there may be repository content with namespaces that are not included
/// n the registry.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. `NamespaceRegistry` has to implement either `\IteratorAggregate`
/// or `\Iterator`. The iterator lets you iterate over all namespaces, with
/// the prefixes as keys and corresponding url as value.
pub trait NamespaceRegistryInterface: Any + fmt::Debug + Send + Sync {
    /// Sets a one-to-one mapping between prefix and uri in the global
    /// namespace registry of this repository.
    ///
    /// Assigning a new prefix to a URI that already exists in the namespace
    /// registry erases the old prefix. In general this can almost always be
    /// done, though an implementation is free to prevent particular
    /// remappings by throwing a `NamespaceException`.
    ///
    /// On the other hand, taking a prefix that is already assigned to a URI
    /// and re-assigning it to a new URI in effect unregisters that URI.
    /// Therefore, the same restrictions apply to this operation as to
    /// `NamespaceRegistryInterface::unregisterNamespace()`:
    ///
    /// - Attempting to re-assign a built-in prefix (jcr, nt, mix, sv, xml, or
    ///   the empty prefix) to a new URI will throw a `NamespaceException`.
    /// - Attempting to register a namespace with a prefix that begins with
    ///   the characters "xml" (in any combination of case) will throw a
    ///   `NamespaceException`.
    /// - An implementation may prevent the re-assignment of any other
    ///   namespace prefixes for implementation-specific reasons by throwing a
    ///   `NamespaceException`.
    ///
    /// - `prefix`: the prefix to be mapped
    /// - `uri`: the URI to be mapped
    ///
    /// # Errors
    ///
    /// - `NamespaceException`: if an attempt is made to re-assign a built-in
    ///   prefix to a new URI or, to register a namespace with a prefix that
    ///   begins with the characters "xml" (in any combination of upper and
    ///   lower-case) or an attempt is made to perform a prefix re-assignment
    ///   that is forbidden for implementation-specific reasons
    /// - `UnsupportedRepositoryOperationException`: if this repository does
    ///   not support namespace registry changes
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to register the namespace
    /// - `RepositoryException`: if another error occurs
    fn register_namespace(&self, prefix: &str, uri: &str) -> Result<(), Thrown>;

    /// Removes the specified namespace URI from namespace registry.
    ///
    /// The following restrictions apply:
    ///
    /// - Attempting to unregister a built-in namespace (jcr, nt, mix, sv, xml
    ///   or the empty namespace) will throw a `NamespaceException`.
    /// - An attempt to unregister a namespace that is not currently
    ///   registered will throw a `NamespaceException`.
    /// - An implementation may prevent the unregistering of any other
    ///   namespace for implementation-specific reasons by throwing a
    ///   `NamespaceException`.
    ///
    /// - `uri`: the URI to be removed
    ///
    /// # Errors
    ///
    /// - `NamespaceException`: unregister a built-in namespace or a namespace
    ///   that is not currently registered or a namespace whose unregistration
    ///   is forbidden for implementation-specific reasons
    /// - `UnsupportedRepositoryOperationException`: if this repository does
    ///   not support namespace registry changes
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to unregister the namespace
    /// - `RepositoryException`: if another error occurs
    fn unregister_namespace_by_uri(&self, uri: &str) -> Result<(), Thrown>;

    /// Returns an array with the keys being the namespace prefixes and the
    /// values being the namespaces URIs.
    fn get_namespaces(&self) -> Result<Vec<(String, String)>, Thrown>;

    /// Returns an array holding all currently registered namespace prefixes.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_prefixes(&self) -> Result<Vec<String>, Thrown>;

    /// Returns an array holding all currently registered namespace URIs.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_uris(&self) -> Result<Vec<String>, Thrown>;

    /// Returns the namespace URI to which the given prefix is mapped.
    ///
    /// - `prefix`: a string
    ///
    /// Returns a string.
    ///
    /// # Errors
    ///
    /// - `NamespaceException`: if a mapping with the specified prefix does
    ///   not exist
    /// - `RepositoryException`: if another error occurs
    fn get_uri(&self, prefix: &str) -> Result<String, Thrown>;

    /// Returns the prefix which is mapped to the given uri.
    ///
    /// - `uri`: a string
    ///
    /// Returns a string.
    ///
    /// # Errors
    ///
    /// - `NamespaceException`: if a mapping with the specified uri does not
    ///   exist
    /// - `RepositoryException`: if another error occurs
    fn get_prefix(&self, uri: &str) -> Result<String, Thrown>;

    /// `foreach` over the object: the URIs, by prefix.
    fn get_iterator(&self) -> Result<NamedIter<String>, Thrown>;
}
