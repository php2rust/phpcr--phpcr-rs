//! `PHPCR\NodeInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/NodeInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use crate::filter::Filter;
use crate::item::Item;
use crate::iter::{Iter, NamedIter};
use crate::node_type::{NodeDefinitionInterface, NodeTypeInterface};
use crate::{ItemInterface, PropertyInterface};

/// A constant for the JCR name `jcr:content`.
///
/// This is the name of a child node declared in `NodeType` `nt:file` and a
/// property declared in `nt:linkedFile`.
pub const JCR_CONTENT: &str = "{http://www.jcp.org/jcr/1.0}content";

/// A constant for the node name `jcr:propertyDefinition` declared in
/// `nt:nodeType`.
pub const JCR_PROPERTY_DEFINITION: &str = "{http://www.jcp.org/jcr/1.0}propertyDefinition";

/// A constant for the node name `jcr:childNodeDefinition` declared in
/// `nt:nodeType`.
pub const JCR_CHILD_NODE_DEFINITION: &str = "{http://www.jcp.org/jcr/1.0}childNodeDefinition";

/// A constant for the node name `jcr:rootVersion` declared in
/// `nt:versionHistory`.
pub const JCR_ROOT_VERSION: &str = "{http://www.jcp.org/jcr/1.0}rootVersion";

/// A constant for the node name `jcr:versionLabels` declared in
/// `nt:versionHistory`.
pub const JCR_VERSION_LABELS: &str = "{http://www.jcp.org/jcr/1.0}versionLabels";

/// A constant for the node name `jcr:frozenNode` declared in `nt:version`.
pub const JCR_FROZEN_NODE: &str = "{http://www.jcp.org/jcr/1.0}frozenNode";

/// The Node interface represents a node in a workspace.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. Nodes have to implement either `\IteratorAggregate` or
/// `\Iterator`. The iterator is equivalent to `getNodes()` with no filter,
/// returning a list of all child nodes. Keys are the child node names, values
/// the node instances.
pub trait NodeInterface: ItemInterface {
    /// Creates a new node at the specified `$relPath`.
    ///
    /// This is session-write method, meaning that the addition of the new
    /// node is dispatched upon `SessionInterface::save()`.
    ///
    /// The `$relPath` provided must not have an index on its final element,
    /// otherwise a `RepositoryException` is thrown.
    ///
    /// If ordering is supported by the node type of the parent node of the
    /// new node then the new node is appended to the end of the child node
    /// list.
    ///
    /// If `$primaryNodeTypeName` is specified, this type will be used (or a
    /// `ConstraintViolationException` thrown if this child type is not
    /// allowed). Otherwise the new node's primary node type will be
    /// determined by the child node definitions in the node types of its
    /// parent. This may occur either immediately, on dispatch (save, whether
    /// within or without transactions) or on persist (save without
    /// transactions, commit within a transaction), depending on the
    /// implementation.
    ///
    /// - `rel_path`: the path of the new node to be created
    /// - `primary_node_type_name`: The name of the primary node type of the
    ///   new node. Optional.
    ///
    /// Returns the node that was added.
    ///
    /// # Errors
    ///
    /// - `ItemExistsException`: if an item at the specified path already
    ///   exists, same-name siblings are not allowed and this implementation
    ///   performs this validation immediately
    /// - `PathNotFoundException`: if the specified path implies intermediary
    ///   Nodes that do not exist or the last element of `relPath` has an
    ///   index, and this implementation performs this validation immediately
    /// - `ConstraintViolationException`: if a node type or
    ///   implementation-specific constraint is violated or if an attempt is
    ///   made to add a node as the child of a property and this
    ///   implementation performs this validation immediately
    /// - `VersionException`: if the node to which the new child is being
    ///   added is read-only due to a checked-in node and this implementation
    ///   performs this validation immediately
    /// - `LockException`: if a lock prevents the addition of the node and
    ///   this implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `InvalidArgumentException`: if `$relPath` is an absolute path
    /// - `RepositoryException`: if the last element of `relPath` has an index
    ///   or if another error occurs
    fn add_node(
        &self,
        rel_path: &str,
        primary_node_type_name: Option<&str>,
    ) -> Result<Arc<dyn NodeInterface>, Thrown>;

    /// Adds a new node with a system-generated name as a direct child of this
    /// node and returns the new node.
    ///
    /// The name of the new node is a system-created JCR name that differs
    /// from the names of all currently persisted child nodes and properties
    /// of this node. If present, the `nameHint` is used as the basis for the
    /// name of the new node.
    ///
    /// This is a session-write method, meaning that the addition of the new
    /// node is dispatched upon `Session::save`
    ///
    /// For the method to successfully add the new child node, the effective
    /// node type of this node must permit residual child nodes (see section
    /// 3.7.2.1 of the JCR 2.1 specification). If this condition is not met, a
    /// `ConstraintViolationException` will be thrown either immediately, on
    /// dispatch (save, whether within or without transactions) or on persist
    /// (save without transactions, commit within a transaction).
    /// Implementations may differ on when this validation is performed.
    ///
    /// A `VersionException` will be thrown either immediately, on dispatch
    /// (save, whether within or without transactions) or on persist (save
    /// without transactions, commit within a transaction), if the node to
    /// which the new child is being added is read-only due to a checked-in
    /// node. Implementations may differ on when this validation is performed.
    ///
    /// A `LockException` will be thrown either immediately, on dispatch
    /// (save, whether within or without transactions) or on persist (save
    /// without transactions, commit within a transaction), if a lock prevents
    /// the addition of the node. Implementations may differ on when this
    /// validation is performed.
    ///
    /// The new node's primary node type will be determined by the residual
    /// child node definitions in the node type of this node. This may occur
    /// either immediately, on dispatch (save, whether within or without
    /// transactions) or on persist (save without transactions, commit within
    /// a transaction), depending on the implementation.
    ///
    /// If ordering is supported by the node type of this node then the new
    /// node is appended to the end of the child node list.
    ///
    /// The behavior of name generation for the new node depends on the form
    /// of the `$nameHint` parameter. If `$nameHint` is:
    ///
    /// - null: The new node name will be generated entirely by the
    ///   repository. The namespace used for the new name may depend on
    ///   implementation-specific configuration.
    /// - "" (the empty string), ":" (colon) or "{}": The new node name will
    ///   be in the empty namespace and the local part of the name will be
    ///   generated by the repository.
    /// - `"somePrefix:"` where `somePrefix` is a syntactically valid
    ///   namespace prefix: The repository will attempt to create a name in
    ///   the namespace represented by that prefix. If the prefix specified
    ///   does not exist, then a `NameSpaceException` is thrown either
    ///   immediately, on dispatch (save, whether within or without
    ///   transactions) or on persist (save without transactions, commit
    ///   within a transaction). If the prefix does exist then the local part
    ///   of the name is generated by the repository.
    /// - `"{someURI}"` where `someURI` is a syntactically valid namespace
    ///   URI: The repository will attempt to create a name in the namespace
    ///   specified. If that namespace has no existing local mapping to a
    ///   prefix then one is automatically created (as per section 3.5.2 of
    ///   the JCR specification). The local part of the name is generated by
    ///   the repository.
    /// - `"somePrefix:localNameHint"` where `somePrefix` is a syntactically
    ///   valid namespace prefix and `localNameHint` is syntactically valid
    ///   local name: The repository will attempt to create a name in the
    ///   namespace represented by that prefix as described in (3), above. The
    ///   local part of the name is generated by the repository using
    ///   `localNameHint` as a basis. The way in which the local name is
    ///   constructed from the hint may vary across implementations.
    /// - `"{someURI}localNameHint"` where `someURI` is a syntactically valid
    ///   namespace URI and `localNameHint` is syntactically valid local name:
    ///   The repository will attempt to create a name in the namespace
    ///   specified as described in (4), above. The local part of the name is
    ///   generated by the repository using `localNameHint` as a basis. The
    ///   way in which the local name is constructed from the hint may vary
    ///   across implementations.
    ///
    /// - `name_hint`: a string to be used as the basis for the created name
    ///   or null
    /// - `primary_node_type_name`: the primary node type of the new node or
    ///   null to have the type guessed
    ///
    /// Returns the newly created node.
    ///
    /// # Errors
    ///
    /// - `ConstraintViolationException`: if this node does not allow residual
    ///   child nodes and this implementation performs this validation
    ///   immediately
    /// - `VersionException`: if this node is read-only due to a checked-in
    ///   node and this implementation performs this validation immediately
    /// - `LockException`: if a lock prevents the addition of the node and
    ///   this implementation performs this validation immediately
    /// - `NamespaceException`: if a namespace prefix is provided in the
    ///   `$nameHint` which does not exist and this implementation performs
    ///   this validation immediately
    fn add_node_auto_named(
        &self,
        name_hint: Option<&str>,
        primary_node_type_name: Option<&str>,
    ) -> Result<Arc<dyn NodeInterface>, Thrown>;

    /// Insert a child node before another child identified by its path.
    ///
    /// If this node supports child node ordering, this method inserts the
    /// child node at `srcChildRelPath` into the child node list at the
    /// position immediately before `destChildRelPath`.
    ///
    /// To place the node `srcChildRelPath` at the end of the list, a
    /// `destChildRelPath` of null is used.
    ///
    /// Note that (apart from the case where `destChildRelPath` is null) both
    /// of these arguments must be relative paths of depth one, in other words
    /// they are the names of the child nodes, possibly suffixed with an
    /// index.
    ///
    /// If `srcChildRelPath` and `destChildRelPath` are the same, then no
    /// change is made.
    ///
    /// This is session-write method, meaning that a change made by this
    /// method is dispatched on save.
    ///
    /// - `src_child_rel_path`: the relative path to the child node (that is,
    ///   name plus possible index) to be moved in the ordering
    /// - `dest_child_rel_path`: the the relative path to the child node (that
    ///   is, name plus possible index) before which the node
    ///   `srcChildRelPath` will be placed
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if ordering is not
    ///   supported on this node
    /// - `ConstraintViolationException`: if an implementation- specific
    ///   ordering restriction is violated and this implementation performs
    ///   this validation immediately instead of waiting until save
    /// - `ItemNotFoundException`: if either parameter is not the relative
    ///   path of a child node of this node
    /// - `VersionException`: if this node is read-only due to a checked-in
    ///   node and this implementation performs this validation immediately
    /// - `LockException`: if a lock prevents the re-ordering and this
    ///   implementation performs this validation immediately
    /// - `InvalidArgumentException`: if `$srcChildRelPath` is an absolute
    ///   path or `$destChildRelPath` is non-null and any of the two paths is
    ///   of depth more than 1
    /// - `RepositoryException`: if another error occurs
    fn order_before(
        &self,
        src_child_rel_path: &str,
        dest_child_rel_path: Option<&str>,
    ) -> Result<(), Thrown>;

    /// Renames this node to the specified `newName`.
    ///
    /// The ordering (if any) of this node among it siblings remains
    /// unchanged.
    ///
    /// This is a session-write method, meaning that the name change is
    /// dispatched upon `Session::save`.
    ///
    /// The `$newName` provided must not have an index, otherwise a
    /// `RepositoryException` is thrown.
    ///
    /// An `ItemExistsException` will be thrown either immediately, on
    /// dispatch (save, whether within or without transactions) or on persist
    /// (save without transactions, commit within a transaction), if there
    /// already exists a sibling item of this node with the specified name and
    /// same-name-siblings are not allowed. Implementations may differ on when
    /// this validation is performed.
    ///
    /// A `ConstraintViolationException` will be thrown either immediately, on
    /// dispatch (save, whether within or without transactions) or on persist
    /// (save without transactions, commit within a transaction), if changing
    /// the name would violate a node type or implementation-specific
    /// constraint. Implementations may differ on when this validation is
    /// performed.
    ///
    /// A `VersionException` will be thrown either immediately, on dispatch
    /// (save, whether within or without transactions) or on persist (save
    /// without transactions, commit within a transaction), if this node is
    /// read-only due to a checked-in node. Implementations may differ on when
    /// this validation is performed.
    ///
    /// A `LockException` will be thrown either immediately, on dispatch
    /// (save, whether within or without transactions) or on persist (save
    /// without transactions, commit within a transaction), if a lock prevents
    /// the name change of the node. Implementations may differ on when this
    /// validation is performed.
    ///
    /// - `new_name`: the new name of this node
    ///
    /// # Errors
    ///
    /// - `ItemExistsException`: if there already exists a sibling item of
    ///   this node with the specified name, same-name siblings are not
    ///   allowed and this implementation performs this validation immediately
    /// - `ConstraintViolationException`: if a node type or
    ///   implementation-specific constraint is violated and this
    ///   implementation performs this validation immediately
    /// - `VersionException`: if this node is read-only due to a checked-in
    ///   node and this implementation performs this validation immediately
    /// - `LockException`: if a lock prevents the name change and this
    ///   implementation performs this validation immediately
    /// - `RepositoryException`: if `$newName` has an index or if another
    ///   error occurs
    fn rename(&self, new_name: &str) -> Result<(), Thrown>;

    /// Defines a value for a property identified by its name.
    ///
    /// Sets the property of this node called `$name` to the specified value.
    /// This method works as factory method to create new properties and as a
    /// shortcut for `PropertyInterface::setValue()`
    ///
    /// The type detection logic is exactly the same as in
    /// `PropertyInterface::setValue`
    ///
    /// If the property does not yet exist, it is created and its property
    /// type determined by the node type of this node. If, based on the name
    /// and value passed, there is more than one property definition that
    /// applies, the repository chooses one definition according to some
    /// implementation- specific criteria.
    ///
    /// Once property with name P has been created, the behavior of a
    /// subsequent `setProperty($p,$v)` may differ across implementations.
    /// Some repositories may allow P to be dynamically re-bound to a
    /// different property definition (based for example, on the new value
    /// being of a different type than the original value) while other
    /// repositories may not allow such dynamic re-binding.
    ///
    /// Passing a null as the second parameter removes the property. It is
    /// equivalent to calling remove on the Property object itself. For
    /// example, `$n->setProperty("P"`, null) would remove property called "P"
    /// of the node `$n`.
    ///
    /// This is a session-write method, meaning that changes made through this
    /// method are dispatched on `SessionInterface::save()`.
    ///
    /// If `$type` is given: The behavior of this method is identical to that
    /// of `setProperty($name`, `$value`) except that the intended property
    /// type is explicitly specified.
    ///
    /// Note: Have a look at the JSR-283 spec and/or API documentation for
    /// more details on what is supposed to happen for different types of
    /// values being passed to this method.
    ///
    /// - `name`: The name of a property of this node
    /// - `value`: The value to be assigned
    /// - `type`: The type to set for the property, optional. Must be a
    ///   constant from `PropertyType`
    ///
    /// Returns The new resp. updated Property object.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if the specified property is a DATE but the
    ///   value cannot be expressed in the ISO 8601-based format defined in
    ///   the JCR 2.0 specification and the implementation does not support
    ///   dates incompatible with that format or if value cannot be converted
    ///   to the type of the specified property or if the property already
    ///   exists and is multi-valued.
    /// - `VersionException`: if this node is versionable and checked-in or is
    ///   non-versionable but its nearest versionable ancestor is checked-in
    ///   and this implementation performs this validation immediately instead
    ///   of waiting until save
    /// - `LockException`: if a lock prevents the setting of the property and
    ///   this implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `ConstraintViolationException`: if the change would violate a
    ///   node-type or other constraint and this implementation performs this
    ///   validation immediately instead of waiting until save
    /// - `UnsupportedRepositoryOperationException`: if the type parameter is
    ///   set and different from the current type and this implementation does
    ///   not support dynamic re-binding
    /// - `RepositoryException`: if another error occurs
    fn set_property(
        &self,
        name: &str,
        value: &Value,
        r#type: Option<i64>,
    ) -> Result<Arc<dyn PropertyInterface>, Thrown>;

    /// Returns the node at `relPath` relative to this node.
    ///
    /// If `relPath` contains a path element that refers to a node with
    /// same-name sibling nodes without explicitly including an index using
    /// the array-style notation (`[x]`), then the index `[1]` is assumed
    /// (indexing of same name siblings begins at 1, not 0, in order to
    /// preserve compatibility with XPath).
    ///
    /// Within the scope of a single Session object, if a Node object has been
    /// acquired, any subsequent call of `getNode` reacquiring the same node
    /// must return a Node object reflecting the same state as the earlier
    /// Node object. Whether this object is actually the same Node instance,
    /// or simply one wrapping the same state, is up to the implementation.
    ///
    /// - `rel_path`: the relative path of the node to retrieve
    ///
    /// Returns the node at `relPath`.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node exists at the specified path or
    ///   the current Session does not read access to the node at the
    ///   specified path, or if `$relPath` is an absolute path
    /// - `RepositoryException`: if another error occurs
    fn get_node(&self, rel_path: &str) -> Result<Arc<dyn NodeInterface>, Thrown>;

    /// Get a set of direct child nodes, optionally filtered by node name
    /// and/or primary or mixin node type.
    ///
    /// This method only returns child nodes, never properties of this node.
    /// If no filters are specified, all accessible child nodes are returned.
    ///
    /// Get all child nodes C of this node where:
    ///
    /// - C is accessible through the current Session
    /// - If the `nameFilter` is not null, C must match at least one of the
    ///   filter expressions.
    /// - If the `typeFilter` is not null, C must be of a node type T that
    ///   matches (by wildcard expansion) at least one of the `typeFilters`.
    ///
    /// The filter can be a single filter expression or an array of filters.
    /// The filter pattern syntax is simply full or partial names with one or
    /// more wildcard characters (`"*"`, also called glob). Note that leading
    /// and trailing whitespace around a filter pattern is taken into account.
    ///
    /// For example,
    ///
    /// `N->getNodes("jcr:*")`
    ///
    /// would return an iterator holding all accessible child nodes of N that
    /// are begin with the prefix 'jcr:'.
    ///
    /// `N->getNodes(array("jcr:*", "myapp:report", "my doc"))`
    ///
    /// would return an iterator holding all accessible child nodes of N that
    /// are either called 'myapp:report', begin with the prefix 'jcr:' or are
    /// called 'my doc'.
    ///
    /// The pattern is matched against the names (not the paths) of the
    /// immediate child nodes of this node.
    ///
    /// If the child nodes of this node have an order then the names are
    /// returned in that order, otherwise the order is undefined.
    ///
    /// If this node has no accessible matching child nodes, then an empty
    /// iterator is returned.
    ///
    /// Note that a match succeeds against a given name if a glob matches
    /// either or both of its qualified or expanded forms.
    ///
    /// The same reacquisition semantics apply as with `getNode($relPath)`.
    ///
    /// - `name_filter`: a filter or an array of filters for the node names to
    ///   find
    /// - `type_filter`: a filter or an array of filters for the node type
    ///   names to find
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_nodes(
        &self,
        name_filter: Option<&Filter>,
        type_filter: Option<&Filter>,
    ) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;

    /// Returns the names of direct child nodes of this node accessible
    /// through the current Session.
    ///
    /// Does not include the names of the properties of this Node. If the
    /// child nodes of this node have an order then the names are returned in
    /// that order, otherwise the order is undefined.
    ///
    /// If this node has no accessible child nodes, then an empty iterator is
    /// returned.
    ///
    /// The optional `$nameFilter` and `$typeFilter` follow the same semantics
    /// as the corresponding parameters of `NodeInterface::getNodes()`
    ///
    /// If the child nodes of this node are ordered, then the names are
    /// returned in that order, otherwise the order is undefined.
    ///
    /// If this node has no accessible matching child nodes, then an empty
    /// iterator is returned.
    ///
    /// Note that a match succeeds against a given name respectively type if a
    /// glob matches either or both of its qualified or expanded forms.
    ///
    /// - `name_filter`: a filter or an array of filters for the node names to
    ///   find
    /// - `type_filter`: a filter or an array of filters for the node type
    ///   names to find
    ///
    /// Returns over all child node names.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_node_names(
        &self,
        name_filter: Option<&Filter>,
        type_filter: Option<&Filter>,
    ) -> Result<Iter<String>, Thrown>;

    /// Returns the property at `relPath` relative to this node.
    ///
    /// The same reacquisition semantics apply as with `getNode(String)`.
    ///
    /// - `rel_path`: the relative path of the property to retrieve
    ///
    /// Returns the property at `relPath`.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no property exists at the specified path
    ///   or if the current Session does not have read access to the specified
    ///   property
    /// - `InvalidArgumentException`: if `$relPath` is an absolute path
    /// - `RepositoryException`: if another error occurs
    fn get_property(&self, rel_path: &str) -> Result<Arc<dyn PropertyInterface>, Thrown>;

    /// Returns the property of this node with name `$name`.
    ///
    /// If `$type` is set, attempts to convert the value to the specified
    /// type. This is a shortcut for `getProperty()->getXX()`
    ///
    /// - `name`: Name of this property
    /// - `type`: Type conversion request, optional. Must be a constant from
    ///   `PropertyType`
    ///
    /// Returns the value of the property with `$name`.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no property exists at the specified path
    ///   or if the current Session does not have read access to the specified
    ///   property
    /// - `ValueFormatException`: if the type or format of the property can
    ///   not be converted to the specified type
    /// - `RepositoryException`: if another error occurs
    fn get_property_value(&self, name: &str, r#type: Option<i64>) -> Result<Value, Thrown>;

    /// If there is a property at `$relPath`, this method behaves exactly as
    /// `getPropertyValue` with no specified type.
    ///
    /// If no property is found at the specified `$relPath`, then
    /// `$defaultValue` is returned.
    ///
    /// The same reacquisition semantics apply as with `getProperty()`
    ///
    /// - `rel_path`: the relative path to the desired property
    /// - `default_value`: the default value if no property `$name` exists
    ///
    /// Returns the value of the property at `$relPath` or `$defaultValue`.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an unexpected error occurs
    fn get_property_value_with_default(
        &self,
        rel_path: &str,
        default_value: &Value,
    ) -> Result<Value, Thrown>;

    /// Get an iterator of properties of this node, potentially filtered by
    /// name.
    ///
    /// This method only returns properties, never child nodes of this node.
    /// If no filters are specified, all accessible properties are returned.
    ///
    /// Gets all properties of this node accessible through the current
    /// Session. If `$nameFilter` is specified, the property names must match
    /// the pattern. A pattern may be a full name or a partial name with one
    /// or more wildcard characters (`"*"`). For example,
    ///
    /// `$n->getProperties("jcr:*")`
    ///
    /// would return an iterator holding all accessible properties of `$n`
    /// that begin with the prefix 'jcr:'.
    ///
    /// `$n->getProperties(array("jcr:*", "myapp:report", "my doc"))`
    ///
    /// would return an iterator holding all accessible properties of `$n`
    /// that are either called 'myapp:report', begin with the prefix 'jcr:' or
    /// are called 'my doc'.
    ///
    /// The pattern is matched against the names (not the paths) of the
    /// properties of this node.
    ///
    /// Note that a match succeeds against a given name if a glob matches
    /// either or both of its qualified or expanded forms.
    ///
    /// If this node has no accessible matching properties, then an empty
    /// iterator is returned.
    ///
    /// The same reacquisition semantics apply as with `getProperty()`.
    ///
    /// - `name_filter`: a name pattern
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_properties(
        &self,
        name_filter: Option<&Filter>,
    ) -> Result<NamedIter<Arc<dyn PropertyInterface>>, Thrown>;

    /// Shortcut for `getProperties` and then getting the values of the
    /// properties.
    ///
    /// Apart from returning php native values instead of properties, this
    /// method has the same semantics as `getProperties()`
    ///
    /// To improve performance, implementations should avoid instantiating the
    /// property objects for this method
    ///
    /// - `name_filter`: a name pattern
    /// - `dereference`: whether to dereference REFERENCE, WEAKREFERENCE and
    ///   PATH properties or just return id/path strings
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_properties_values(
        &self,
        name_filter: Option<&Filter>,
        dereference: bool,
    ) -> Result<PhpArray, Thrown>;

    /// Returns the primary child item of the current node.
    ///
    /// The primary node type of this node may specify one child item (child
    /// node or property) of this node as the primary child item. This method
    /// returns that item.
    ///
    /// In cases where the primary child item specifies the name of a set
    /// same-name sibling child nodes, the node returned will be the one among
    /// the same-name siblings with index `[1]`.
    ///
    /// The same reacquisition semantics apply as with `getNode(String)`.
    ///
    /// Returns the primary child item.
    ///
    /// # Errors
    ///
    /// - `ItemNotFoundException`: if this node does not have a primary child
    ///   item, either because none is declared in the node type or because a
    ///   declared primary item is not present on this node instance, or
    ///   because none accessible through the current Session
    /// - `RepositoryException`: if another error occurs
    fn get_primary_item(&self) -> Result<Item, Thrown>;

    /// Returns the identifier of the current node.
    ///
    /// Applies to both referenceable and non-referenceable nodes.
    ///
    /// Returns the identifier of this node.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_identifier(&self) -> Result<String, Thrown>;

    /// This method returns the index of this node within the ordered set of
    /// its same-name sibling nodes.
    ///
    /// This index is the one used to address same-name siblings using the
    /// square-bracket notation, e.g., `/a[3]/b[4]`. Note that the index
    /// always starts at 1 (not 0), for compatibility with XPath. As a result,
    /// for nodes that do not have same-name-siblings, this method will always
    /// return 1.
    ///
    /// Returns the index of this node within the ordered set of its same-name
    /// sibling nodes.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_index(&self) -> Result<i64, Thrown>;

    /// This method returns all REFERENCE properties that refer to this node,
    /// have the specified name and that are accessible through the current
    /// Session.
    ///
    /// If the name parameter is null then all referring REFERENCES are
    /// returned regardless of name.
    ///
    /// Some implementations may only return properties that have been
    /// persisted. Some may return both properties that have been persisted
    /// and those that have been dispatched but not persisted (for example,
    /// those saved within a transaction but not yet committed) while others
    /// implementations may return these two categories of property as well as
    /// properties that are still pending and not yet dispatched.
    ///
    /// In implementations that support versioning, this method does not
    /// return properties that are part of the frozen state of a version in
    /// version storage.
    ///
    /// If this node has no referring properties with the specified name, an
    /// empty iterator is returned.
    ///
    /// - `name`: name of referring REFERENCE properties to be returned; if
    ///   null then all referring REFERENCEs are returned
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_references(
        &self,
        name: Option<&str>,
    ) -> Result<NamedIter<Arc<dyn PropertyInterface>>, Thrown>;

    /// This method returns all WEAKREFERENCE properties that refer to this
    /// node, have the specified name and that are accessible through the
    /// current Session.
    ///
    /// If the name parameter is null then all referring WEAKREFERENCE are
    /// returned regardless of name.
    ///
    /// Some level 2 implementations may only return properties that have been
    /// saved (in a transactional setting this includes both those properties
    /// that have been saved but not yet committed, as well as properties that
    /// have been committed). Other level 2 implementations may additionally
    /// return properties that have been added within the current Session but
    /// are not yet saved.
    ///
    /// In implementations that support versioning, this method does not
    /// return properties that are part of the frozen state of a version in
    /// version storage.
    ///
    /// If this node has no referring properties with the specified name, an
    /// empty iterator is returned.
    ///
    /// - `name`: name of referring WEAKREFERENCE properties to be returned;
    ///   if null then all referring WEAKREFERENCEs are returned
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_weak_references(
        &self,
        name: Option<&str>,
    ) -> Result<NamedIter<Arc<dyn PropertyInterface>>, Thrown>;

    /// Indicates whether a node exists at `relPath`.
    ///
    /// Returns true if a node accessible through the current Session exists
    /// at `relPath` and false otherwise.
    ///
    /// - `rel_path`: the path of a (possible) node
    ///
    /// Returns true if a node exists at `relPath`; false otherwise.
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if `$relPath` is an absolute path
    /// - `RepositoryException`: if an error occurs
    fn has_node(&self, rel_path: &str) -> Result<bool, Thrown>;

    /// Indicates whether a property exists at `relPath`.
    ///
    /// Returns true if a property accessible through the current Session
    /// exists at `relPath` and false otherwise.
    ///
    /// - `rel_path`: the path of a (possible) property
    ///
    /// Returns true if a property exists at `relPath`; false otherwise.
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if `$relPath` is an absolute path
    /// - `RepositoryException`: if an error occurs
    fn has_property(&self, rel_path: &str) -> Result<bool, Thrown>;

    /// Indicates whether this node has any child nodes.
    ///
    /// Returns true if this node has one or more child nodes accessible
    /// through the current Session; false otherwise.
    ///
    /// Returns true if this node has one or more child nodes; false
    /// otherwise.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn has_nodes(&self) -> Result<bool, Thrown>;

    /// Indicates whether this node has properties.
    ///
    /// Returns true if this node has one or more properties accessible
    /// through the current Session; false otherwise.
    ///
    /// Returns true if this node has one or more properties; false otherwise.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn has_properties(&self) -> Result<bool, Thrown>;

    /// Returns the primary node type in effect for this node.
    ///
    /// Which `NodeType` is returned when this method is called on the root
    /// node of a workspace is up to the implementation.
    ///
    /// Returns a `NodeType` object.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_primary_node_type(&self) -> Result<Arc<dyn NodeTypeInterface>, Thrown>;

    /// Returns an array of `NodeType` objects representing the mixin node
    /// types in effect for this node.
    ///
    /// This includes only those mixin types explicitly assigned to this node.
    /// It does not include mixin types inherited through the addition of
    /// supertypes to the primary type hierarchy or through the addition of
    /// supertypes to the type hierarchy of any of the declared mixin types.
    ///
    /// Returns an array of mixin node types.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_mixin_node_types(&self) -> Result<Vec<Arc<dyn NodeTypeInterface>>, Thrown>;

    /// Returns true if this node is of the specified primary node type or
    /// mixin type, or a subtype thereof.
    ///
    /// Returns false otherwise. This method respects the effective node type
    /// of the node.
    ///
    /// - `node_type_name`: the name of a node type
    ///
    /// Returns true if this node is of the specified primary node type or
    /// mixin type, or a subtype thereof. Returns false otherwise.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn is_node_type(&self, node_type_name: &str) -> Result<bool, Thrown>;

    /// Changes the primary node type of this node to `nodeTypeName`.
    ///
    /// Also immediately changes this node's `jcr:primaryType` property
    /// appropriately. Semantically, the new node type may take effect
    /// immediately or on dispatch but must take effect on persist. Whichever
    /// behavior is adopted it must be the same as the behavior adopted for
    /// `addMixin()` (see below) and the behavior that occurs when a node is
    /// first created.
    ///
    /// - `node_type_name`: the name of the new node type
    ///
    /// # Errors
    ///
    /// - `ConstraintViolationException`: if the specified primary node type
    ///   creates a type conflict and this implementation performs this
    ///   validation immediately
    /// - `NoSuchNodeTypeException`: if the specified `nodeTypeName` is not
    ///   recognized and this implementation performs this validation
    ///   immediately
    /// - `VersionException`: if this node is read-only due to a checked-in
    ///   node and this implementation performs this validation immediately
    /// - `LockException`: if a lock prevents the change of the primary node
    ///   type and this implementation performs this validation immediately
    /// - `RepositoryException`: if another error occurs
    fn set_primary_type(&self, node_type_name: &str) -> Result<(), Thrown>;

    /// Adds the mixin node type named `$mixinName` to this node.
    ///
    /// If this node is already of type `$mixinName` (either due to a
    /// previously added mixin or due to its primary type, through
    /// inheritance) then this method has no effect. Otherwise `$mixinName` is
    /// added to this node's `jcr:mixinTypes` property.
    ///
    /// Semantically, the new node type may take effect immediately, on
    /// dispatch or on persist. The behavior is adopted must be the same as
    /// the behavior adopted for `NodeInterface::setPrimaryType()` and the
    /// behavior that occurs when a node is first created.
    ///
    /// A `ConstraintViolationException` is thrown either immediately or on
    /// save if a conflict with another assigned mixin or the primary node
    /// type occurs or for an implementation-specific reason. Implementations
    /// may differ on when this validation is done.
    ///
    /// In some implementations it may only be possible to add mixin types
    /// before a a node is persisted for the first time. In such cases any
    /// later calls to `$addMixin` will throw a `ConstraintViolationException`
    /// either immediately, on dispatch or on persist.
    ///
    /// - `mixin_name`: the name of the mixin node type to be added
    ///
    /// # Errors
    ///
    /// - `NoSuchNodeTypeException`: if the specified `mixinName` is not
    ///   recognized and this implementation performs this validation
    ///   immediately instead of waiting until save
    /// - `ConstraintViolationException`: if the specified mixin node type is
    ///   prevented from being assigned
    /// - `VersionException`: if this node is versionable and checked-in or is
    ///   non-versionable but its nearest versionable ancestor is checked-in
    ///   and this implementation performs this validation immediately instead
    ///   of waiting until save
    /// - `LockException`: if a lock prevents the addition of the mixin and
    ///   this implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `RepositoryException`: if another error occurs
    fn add_mixin(&self, mixin_name: &str) -> Result<(), Thrown>;

    /// Removes the specified mixin node type from this node and removes
    /// `mixinName` from this node's `jcr:mixinTypes` property.
    ///
    /// Both the semantic change in effective node type and the persistence of
    /// the change to the `jcr:mixinTypes` property occur on persist.
    ///
    /// - `mixin_name`: the name of the mixin node type to be removed
    ///
    /// # Errors
    ///
    /// - `NoSuchNodeTypeException`: if the specified `mixinName` is not
    ///   currently assigned to this node and this implementation performs
    ///   this validation immediately
    /// - `ConstraintViolationException`: if the specified mixin node type is
    ///   prevented from being removed and this implementation performs this
    ///   validation immediately
    /// - `VersionException`: if this node is read-only due to a checked-in
    ///   node and this implementation performs this validation immediately
    /// - `LockException`: if a lock prevents the removal of the mixin and
    ///   this implementation performs this validation immediately
    /// - `RepositoryException`: if another error occurs
    fn remove_mixin(&self, mixin_name: &str) -> Result<(), Thrown>;

    /// Sets this node's mixin node types to those named in `$mixinNames` and
    /// sets this node's `jcr:mixinTypes` property accordingly.
    ///
    /// Any previous mixins are removed.
    ///
    /// Semantically, the new node type may take effect immediately, on
    /// dispatch or on persist. The behavior adopted must be the same as the
    /// behavior adopted for `setPrimaryType` and the behavior that occurs
    /// when a node is first created.
    ///
    /// This method adds (and if necessary removes) mixins in a single atomic
    /// step, avoiding constraint violations that might occur if the steps
    /// were done individually. This can be useful when changing node types
    /// while preserving existing content.
    ///
    /// A `ConstraintViolationException` is thrown either immediately, on
    /// dispatch or on persist, if a conflict occurs within the set of
    /// assigned mixins or the primary node type or for an
    /// implementation-specific reason. Implementations may differ on when
    /// this validation is done.
    ///
    /// In some implementations it may only be possible to set mixin types
    /// before a node is persisted for the first time. In such cases any later
    /// calls to `setMixins` will throw a `ConstraintViolationException`
    /// either immediately, on dispatch or on persist.
    ///
    /// A `NoSuchNodeTypeException` is thrown either immediately, on dispatch
    /// or on persist, if one or more of the specified `$mixinNames` are not
    /// recognized. Implementations may differ on when this validation is
    /// done.
    ///
    /// A `VersionException` is thrown either immediately, on dispatch or on
    /// persist, if this node is read-only due to a checked-in node.
    /// Implementations may differ on when this validation is done.
    ///
    /// A `LockException` is thrown either immediately, on dispatch or on
    /// persist, if a lock prevents the assignment of the mixins.
    /// Implementations may differ on when this validation is done.
    ///
    /// - `mixin_names`: the names of the mixin node types to be set
    ///
    /// # Errors
    ///
    /// - `NoSuchNodeTypeException`: if one or more of the specified
    ///   `$mixinNames` are not recognized and this implementation performs
    ///   this validation immediately
    /// - `ConstraintViolationException`: if the specified mixin node types
    ///   create a conflict and this implementation performs this validation
    ///   immediately
    /// - `VersionException`: if this node is read-only due to a checked-in
    ///   node and this implementation performs this validation immediately
    /// - `LockException`: if a lock prevents the assignment of the mixins and
    ///   this implementation performs this validation immediately
    /// - `RepositoryException`: if another error occurs
    fn set_mixins(&self, mixin_names: &[String]) -> Result<(), Thrown>;

    /// Determine if a mixin node type may be added to the current node.
    ///
    /// Returns true if the specified mixin node type called `$mixinName` can
    /// be added to this node. Returns false otherwise. A result of false must
    /// be returned in each of the following cases:
    ///
    /// - The mixin's definition conflicts with an existing primary or mixin
    ///   node type of this node.
    /// - This node is versionable and checked-in or is non-versionable and
    ///   its nearest versionable ancestor is checked-in.
    /// - This node is protected (as defined in this node's `NodeDefinition`,
    ///   found in the node type of this node's parent).
    /// - An access control restriction would prevent the addition of the
    ///   mixin.
    /// - A lock would prevent the addition of the mixin.
    /// - An implementation-specific restriction would prevent the addition of
    ///   the mixin.
    ///
    /// - `mixin_name`: the name of the mixin to be tested
    ///
    /// Returns true if the specified mixin node type, `mixinName`, can be
    /// added to this node; false otherwise.
    ///
    /// # Errors
    ///
    /// - `NoSuchNodeTypeException`: if the specified mixin node type name is
    ///   not recognized
    /// - `RepositoryException`: if another error occurs
    fn can_add_mixin(&self, mixin_name: &str) -> Result<bool, Thrown>;

    /// Returns the node definition that applies to this node.
    ///
    /// In some cases there may appear to be more than one definition that
    /// could apply to this node. However, it is assumed that upon creation of
    /// this node, a single particular definition was used and it is that
    /// definition that this method returns. How this governing definition is
    /// selected upon node creation from among others which may have been
    /// applicable is an implementation issue and is not covered by this
    /// specification. The `NodeDefinition` returned when this method is
    /// called on the root node of a workspace is also up to the
    /// implementation.
    ///
    /// Returns a `NodeDefinition` object.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_definition(&self) -> Result<Arc<dyn NodeDefinitionInterface>, Thrown>;

    /// Updates a node corresponding to the current one in the given
    /// workspace.
    ///
    /// If this node does have a corresponding node in the workspace
    /// `srcWorkspace`, then this replaces this node and its subgraph with a
    /// clone of the corresponding node and its subgraph. If this node does
    /// not have a corresponding node in the workspace `srcWorkspace`, then
    /// the update method has no effect.
    ///
    /// If the update succeeds the changes made are persisted immediately,
    /// there is no need to call save.
    ///
    /// Note that update does not respect the checked-in status of nodes. An
    /// update may change a node even if it is currently checked-in (This fact
    /// is only relevant in an implementation that supports versioning).
    ///
    /// - `src_workspace`: the name of the source workspace
    ///
    /// # Errors
    ///
    /// - `NoSuchWorkspaceException`: if `srcWorkspace` does not exist
    /// - `InvalidItemStateException`: if this Session (not necessarily this
    ///   Node) has pending unsaved changes
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to perform the operation
    /// - `LockException`: if a lock prevents the update
    /// - `RepositoryException`: if another error occurs
    fn update(&self, src_workspace: &str) -> Result<(), Thrown>;

    /// Returns the absolute path of the node in the specified workspace that
    /// corresponds to this node.
    ///
    /// - `workspace_name`: the name of the workspace
    ///
    /// Returns the absolute path to the corresponding node.
    ///
    /// # Errors
    ///
    /// - `ItemNotFoundException`: if no corresponding node is found
    /// - `NoSuchWorkspaceException`: if the workspace is unknown
    /// - `AccessDeniedException`: if the current session has insufficient
    ///   access capabilities to perform this operation
    /// - `RepositoryException`: if another error occurs
    fn get_corresponding_node_path(&self, workspace_name: &str) -> Result<String, Thrown>;

    /// Returns an iterator over all nodes that are in the shared set of this
    /// node.
    ///
    /// If this node is not shared then the returned iterator contains only
    /// this node.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_shared_set(&self) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;

    /// Removes this node and every other node in the shared set of this node.
    ///
    /// This removal must be done atomically, i.e., if one of the nodes cannot
    /// be removed, the method throws the exception `NodeInterface::remove()`
    /// would have thrown in that case, and none of the nodes are removed.
    ///
    /// If this node is not shared this method removes only this node.
    ///
    /// # Errors
    ///
    /// - `VersionException`: if the parent node of this item is versionable
    ///   and checked-in or is non-versionable but its nearest versionable
    ///   ancestor is checked-in and this implementation performs this
    ///   validation immediately
    /// - `LockException`: if a lock prevents the removal of this item and
    ///   this implementation performs this validation immediately
    /// - `ConstraintViolationException`: if removing the specified item would
    ///   violate a node type or implementation-specific constraint and this
    ///   implementation performs this validation immediately
    /// - `RepositoryException`: if another error occurs
    fn remove_shared_set(&self) -> Result<(), Thrown>;

    /// Removes this node, but does not remove any other node in the shared
    /// set of this node.
    ///
    /// # Errors
    ///
    /// - `VersionException`: if the parent node of this item is versionable
    ///   and checked-in or is non-versionable but its nearest versionable
    ///   ancestor is checked-in and this implementation performs this
    ///   validation immediately instead of waiting until save
    /// - `LockException`: if a lock prevents the removal of this item and
    ///   this implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `ConstraintViolationException`: if removing the specified item would
    ///   violate a node type or implementation-specific constraint and this
    ///   implementation performs this validation immediately instead of
    ///   waiting until save
    /// - `RepositoryException`: if this node cannot be removed without
    ///   removing another node in the shared set of this node or another
    ///   error occurs
    fn remove_share(&self) -> Result<(), Thrown>;

    /// Determine if the current node is currently checked out.
    ///
    /// Returns false if this node is currently in the checked-in state
    /// (either due to its own status as a versionable node or due to the
    /// effect of a versionable node being checked in above it). Otherwise
    /// this method returns true. This includes the case where the repository
    /// does not support versioning (and therefore all nodes are always
    /// "checked-out", by default).
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn is_checked_out(&self) -> Result<bool, Thrown>;

    /// Determine if the current node has been locked.
    ///
    /// Returns true if this node is locked either as a result of a lock held
    /// by this node or by a deep lock on a node above this node; otherwise
    /// returns false. This includes the case where a repository does not
    /// support locking (in which case all nodes are "unlocked" by default).
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn is_locked(&self) -> Result<bool, Thrown>;

    /// Causes the lifecycle state of this node to undergo the specified
    /// transition.
    ///
    /// This method may change the value of the `jcr:currentLifecycleState`
    /// property, in most cases it is expected that the implementation will
    /// change the value to that of the passed transition parameter, though
    /// this is an implementation-specific issue. If the
    /// `jcr:currentLifecycleState` property is changed the change is
    /// persisted immediately, there is no need to call save.
    ///
    /// - `transition`: a state transition
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support lifecycle actions or if this node does not have the
    ///   `mix:lifecycle` mixin
    /// - `InvalidLifecycleTransitionException`: if the lifecycle transition
    ///   is not successful
    /// - `RepositoryException`: if another error occurs
    fn follow_lifecycle_transition(&self, transition: &str) -> Result<(), Thrown>;

    /// Returns the list of valid state transitions for this node.
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: if this implementation
    ///   does not support lifecycle actions or if this node does not have the
    ///   `mix:lifecycle` mixin
    /// - `RepositoryException`: if another error occurs
    fn get_allowed_lifecycle_transitions(&self) -> Result<Vec<String>, Thrown>;
    /// `foreach` over the node: its child nodes, by name, as
    /// [`NodeInterface::get_nodes`] without a filter gives them.
    fn get_iterator(&self) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown> {
        self.get_nodes(None, None)
    }
}
