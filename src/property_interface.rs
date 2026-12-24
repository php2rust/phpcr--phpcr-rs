//! `PHPCR\PropertyInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/PropertyInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};

use crate::iter::Iter;
use crate::node_type::PropertyDefinitionInterface;
use crate::one_or_many::OneOrMany;
use crate::{ItemInterface, NodeInterface};

/// A constant for the property name `jcr:primaryType` (in extended form),
/// declared in node type `nt:base`.
pub const JCR_PRIMARY_TYPE: &str = "{http://www.jcp.org/jcr/1.0}primaryType";

/// A constant for the property name `jcr:mixinTypes` (in extended form),
/// declared in node type `nt:base`.
pub const JCR_MIXIN_TYPES: &str = "{http://www.jcp.org/jcr/1.0}mixinTypes";

/// A constant for the property name `jcr:content` (in extended form),
/// declared in node type `nt:linkedFile`.
///
/// Note: `jcr:content` is also the name of a child node declared in
/// `nt:file`.
pub const JCR_CONTENT: &str = "{http://www.jcp.org/jcr/1.0}content";

/// A constant for the property name `jcr:data` (in extended form), declared
/// in node type `nt:resource`.
pub const JCR_DATA: &str = "{http://www.jcp.org/jcr/1.0}data";

/// A constant for the property name `jcr:protocol` (in extended form),
/// declared in node type `nt:address`.
pub const JCR_PROTOCOL: &str = "{http://www.jcp.org/jcr/1.0}protocol";

/// A constant for the property name `jcr:host` (in extended form), declared
/// in node type `nt:address`.
pub const JCR_HOST: &str = "{http://www.jcp.org/jcr/1.0}host";

/// A constant for the property name `jcr:port` (in extended form), declared
/// in node type `nt:address`.
pub const JCR_PORT: &str = "{http://www.jcp.org/jcr/1.0}port";

/// A constant for the property name `jcr:repository` (in extended form),
/// declared in node type `nt:address`.
pub const JCR_REPOSITORY: &str = "{http://www.jcp.org/jcr/1.0repository";

/// A constant for the property name `jcr:workspace` (in extended form),
/// declared in node type `nt:address`.
pub const JCR_WORKSPACE: &str = "{http://www.jcp.org/jcr/1.0}workspace";

/// A constant for the property name `jcr:path` (in extended form), declared
/// in node type `nt:address`.
pub const JCR_PATH: &str = "{http://www.jcp.org/jcr/1.0}path";

/// A constant for the property name `jcr:id` (in extended form), declared in
/// node type `nt:address`.
pub const JCR_ID: &str = "{http://www.jcp.org/jcr/1.0}id";

/// A constant for the property name `jcr:uuid` (in extended form), declared
/// in node type `mix:referenceable`.
pub const JCR_UUID: &str = "{http://www.jcp.org/jcr/1.0}uuid";

/// A constant for the property name `jcr:title` (in extended form), declared
/// in node types `mix:title` and `nt:activity`.
pub const JCR_TITLE: &str = "{http://www.jcp.org/jcr/1.0}title";

/// A constant for the property name `jcr:description` (in extended form),
/// declared in node type `mix:title`.
pub const JCR_DESCRIPTION: &str = "{http://www.jcp.org/jcr/1.0}description";

/// A constant for the property name `jcr:created` (in extended form),
/// declared in node types `mix:created` and `nt:version`.
pub const JCR_CREATED: &str = "{http://www.jcp.org/jcr/1.0}created";

/// A constant for the property name `jcr:createdBy` (in extended form),
/// declared in node type `mix:created`.
pub const JCR_CREATED_BY: &str = "{http://www.jcp.org/jcr/1.0}createdBy";

/// A constant for the property name `jcr:lastModified` (in extended form),
/// declared in node type `mix:lastModified`.
pub const JCR_LAST_MODIFIED: &str = "{http://www.jcp.org/jcr/1.0}lastModified";

/// A constant for the property name `jcr:lastModifiedBy` (in extended form),
/// declared in node type `mix:lastModified`.
pub const JCR_LAST_MODIFIED_BY: &str = "{http://www.jcp.org/jcr/1.0}lastModifiedBy";

/// A constant for the property name `jcr:language` (in extended form),
/// declared in node types `mix:language` and `nt:query`.
pub const JCR_LANGUAGE: &str = "{http://www.jcp.org/jcr/1.0}language";

/// A constant for the property name `jcr:mimeType` (in extended form),
/// declared in node type `mix:mimeType`.
pub const JCR_MIMETYPE: &str = "{http://www.jcp.org/jcr/1.0}mimeType";

/// A constant for the property name `jcr:encoding` (in extended form),
/// declared in node type `mix:mimeType`.
pub const JCR_ENCODING: &str = "{http://www.jcp.org/jcr/1.0}encoding";

/// A constant for the property name `jcr:nodeTypeName` (in extended form),
/// declared in node type `nt:nodeType`.
pub const JCR_NODE_TYPE_NAME: &str = "{http://www.jcp.org/jcr/1.0}nodeTypeName";

/// A constant for the property name `jcr:supertypes` (in extended form),
/// declared in node type `nt:nodeType`.
pub const JCR_SUPERTYPES: &str = "{http://www.jcp.org/jcr/1.0}supertypes";

/// A constant for the property name `jcr:isAbstract` (in extended form),
/// declared in node type `nt:nodeType`.
pub const JCR_IS_ABSTRACT: &str = "{http://www.jcp.org/jcr/1.0}isAbstract";

/// A constant for the property name `jcr:isMixin` (in extended form),
/// declared in node type `nt:nodeType`.
pub const JCR_IS_MIXIN: &str = "{http://www.jcp.org/jcr/1.0}isMixin";

/// A constant for the property name `jcr:hasOrderableChildNodes` (in extended
/// form), declared in node type `nt:nodeType`.
pub const JCR_HAS_ORDERABLE_CHILD_NODES: &str =
    "{http://www.jcp.org/jcr/1.0}hasOrderableChildNodes";

/// A constant for the property name `jcr:primaryItemName` (in extended form),
/// declared in node type `nt:nodeType`.
pub const JCR_PRIMARY_ITEM_NAME: &str = "{http://www.jcp.org/jcr/1.0}primaryItemName";

/// A constant for the property name `jcr:name` (in extended form), declared
/// in node types `nt:propertyDefinition` and `nt:childNodeDefinition`.
pub const JCR_NAME: &str = "{http://www.jcp.org/jcr/1.0}name";

/// A constant for the property name `jcr:autoCreated` (in extended form),
/// declared in node types `nt:propertyDefinition` and
/// `nt:childNodeDefinition`.
pub const JCR_AUTOCREATED: &str = "{http://www.jcp.org/jcr/1.0}autoCreated";

/// A constant for the property name `jcr:mandatory` (in extended form),
/// declared in node types `nt:propertyDefinition` and
/// `nt:childNodeDefinition`.
pub const JCR_MANDATORY: &str = "{http://www.jcp.org/jcr/1.0}mandatory";

/// A constant for the property name `jcr:protected` (in extended form),
/// declared in node types `nt:propertyDefinition` and
/// `nt:childNodeDefinition`.
pub const JCR_PROTECTED: &str = "{http://www.jcp.org/jcr/1.0}protected";

/// A constant for the property name `jcr:onParentVersion` (in extended form),
/// declared in node types `nt:propertyDefinition` and
/// `nt:childNodeDefinition`.
pub const JCR_ON_PARENT_VERSION: &str = "{http://www.jcp.org/jcr/1.0}onParentVersion";

/// A constant for the property name `jcr:requiredType` (in extended form),
/// declared in node type `nt:propertyDefinition`.
pub const JCR_REQUIRED_TYPE: &str = "{http://www.jcp.org/jcr/1.0}requiredType";

/// A constant for the property name `jcr:valueConstraints` (in extended
/// form), declared in node type `nt:propertyDefinition`.
pub const JCR_VALUE_CONSTRAINTS: &str = "{http://www.jcp.org/jcr/1.0}valueConstraints";

/// A constant for the property name `jcr:defaultValues` (in extended form),
/// declared in node type `nt:propertyDefinition`.
pub const JCR_DEFAULT_VALUES: &str = "{http://www.jcp.org/jcr/1.0}defaultValues";

/// A constant for the property name `jcr:multiple` (in extended form),
/// declared in node type `nt:propertyDefinition`.
pub const JCR_MULTIPLE: &str = "{http://www.jcp.org/jcr/1.0}multiple";

/// A constant for the property name `jcr:requiredPrimaryTypes` (in extended
/// form), declared in node type `nt:childNodeDefinition`.
pub const JCR_REQUIRED_PRIMARY_TYPES: &str = "{http://www.jcp.org/jcr/1.0}requiredPrimaryTypes";

/// A constant for the property name `jcr:defaultPrimaryType` (in extended
/// form), declared in node type `nt:childNodeDefinition`.
pub const JCR_DEFAULT_PRIMARY_TYPE: &str = "{http://www.jcp.org/jcr/1.0}defaultPrimaryType";

/// A constant for the property name `jcr:sameNameSiblings` (in extended
/// form), declared in node type `nt:childNodeDefinition`.
pub const JCR_SAME_NAME_SIBLINGS: &str = "{http://www.jcp.org/jcr/1.0}sameNameSiblings";

/// A constant for the property name `jcr:lockOwner` (in extended form),
/// declared in node type `mix:lockable`.
pub const JCR_LOCK_OWNER: &str = "{http://www.jcp.org/jcr/1.0}lockOwner";

/// A constant for the property name `jcr:lockIsDeep` (in extended form),
/// declared in node type `mix:lockable`.
pub const JCR_LOCK_IS_DEEP: &str = "{http://www.jcp.org/jcr/1.0}lockIsDeep";

/// A constant for the property name `jcr:lifecyclePolicy` (in extended form),
/// declared in node type `mix:lifecycle`.
pub const JCR_LIFECYCLE_POLICY: &str = "{http://www.jcp.org/jcr/1.0}lifecyclePolicy";

/// A constant for the property name `jcr:currentLifecycleState` (in extended
/// form), declared in node type `mix:lifecycle`.
pub const JCR_CURRENT_LIFECYCLE_STATE: &str = "{http://www.jcp.org/jcr/1.0}currentLifecycleState";

/// A constant for the property name `jcr:isCheckedOut` (in extended form),
/// declared in node type `mix:simpleVersionable`.
pub const JCR_IS_CHECKED_OUT: &str = "{http://www.jcp.org/jcr/1.0}isCheckedOut";

/// A constant for the property name `jcr:frozenPrimaryType` (in extended
/// form), declared in node type `nt:frozenNode`.
pub const JCR_FROZEN_PRIMARY_TYPE: &str = "{http://www.jcp.org/jcr/1.0}frozenPrimaryType";

/// A constant for the property name `jcr:frozenMixinTypes` (in extended
/// form), declared in node type `nt:frozenNode`.
pub const JCR_FROZEN_MIXIN_TYPES: &str = "{http://www.jcp.org/jcr/1.0}frozenMixinTypes";

/// A constant for the property name `jcr:frozenUuid` (in extended form),
/// declared in node type `nt:frozenNode`.
pub const JCR_FROZEN_UUID: &str = "{http://www.jcp.org/jcr/1.0}frozenUuid";

/// A constant for the property name `jcr:versionHistory` (in extended form),
/// declared in node type `mix:versionable`.
pub const JCR_VERSION_HISTORY: &str = "{http://www.jcp.org/jcr/1.0}versionHistory";

/// A constant for the property name `jcr:baseVersion` (in extended form),
/// declared in node type `mix:versionable`.
pub const JCR_BASE_VERSION: &str = "{http://www.jcp.org/jcr/1.0}baseVersion";

/// A constant for the property name `jcr:predecessors` (in extended form),
/// declared in node types `mix:versionable` and `nt:version`.
pub const JCR_PREDECESSORS: &str = "{http://www.jcp.org/jcr/1.0}predecessors";

/// A constant for the property name `jcr:mergeFailed` (in extended form),
/// declared in node type `mix:versionable`.
pub const JCR_MERGE_FAILED: &str = "{http://www.jcp.org/jcr/1.0}mergeFailed";

/// A constant for the property name `jcr:activity` (in extended form),
/// declared in node types `mix:versionable` and `nt:version`.
pub const JCR_ACTIVITY: &str = "{http://www.jcp.org/jcr/1.0}activity";

/// A constant for the property name `jcr:configuration` (in extended form),
/// declared in node type `mix:versionable`.
pub const JCR_CONFIGURATION: &str = "{http://www.jcp.org/jcr/1.0}configuration";

/// A constant for the property name `jcr:versionableUuid` (in extended form),
/// declared in node type `nt:version`.
pub const JCR_VERSIONABLE_UUID: &str = "{http://www.jcp.org/jcr/1.0}versionableUuid";

/// A constant for the property name `jcr:copiedFrom` (in extended form),
/// declared in node type `nt:version`.
pub const JCR_COPIED_FROM: &str = "{http://www.jcp.org/jcr/1.0}copiedFrom";

/// A constant for the property name `jcr:successors` (in extended form),
/// declared in node type `nt:version`.
pub const JCR_SUCCESSORS: &str = "{http://www.jcp.org/jcr/1.0}successors";

/// A constant for the property name `jcr:childVersionHistory` (in extended
/// form), declared in node type `nt:versionedChild`.
pub const JCR_CHILD_VERSION_HISTORY: &str = "{http://www.jcp.org/jcr/1.0}childVersionHistory";

/// A constant for the property name `jcr:root` (in extended form), declared
/// in node type `nt:configuration`.
pub const JCR_ROOT: &str = "{http://www.jcp.org/jcr/1.0}root";

/// A constant for the property name `jcr:statement` (in extended form),
/// declared in node type `nt:query`.
pub const JCR_STATEMENT: &str = "{http://www.jcp.org/jcr/1.0}statement";

/// The property interface describes how an item property shall look like.
///
/// A Property object represents the smallest granularity of content storage.
/// It has a single parent node and no children. A property consists of a name
/// and a value, or in the case of multi-value properties, a set of values all
/// of the same type.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. Properties have to implement either `\IteratorAggregate` or
/// `\Iterator`. The iterator is equivalent to `getValue()` returning an
/// iterator of all values of this property (which is exactly one except for
/// multi-valued properties). The iterator keys have no significant meaning.
///
/// PHPCR Note: We removed the Value interface and consequently the
/// `getValue()` and `getValues()` methods. If you just want the property
/// value in its native type, use `getValue`, or just
/// `NodeInterface::getPropertyValue`. The `PropertyInterface::getXX` methods
/// also work for multi-valued properties. They return arrays in case of
/// multi-valued. `PropertyInterface::setValue` completely replaces the
/// `ValueFactory::createValue` method.
pub trait PropertyInterface: ItemInterface {
    /// Sets the value of this property to the value.
    ///
    /// If the type parameter is present and this implementation supports
    /// dynamic re-binding of properties, this property changes its type.
    /// First, a conversion of value into that type should be attempted which
    /// maybe throw a `ValueFormatException`. If the node type does not allow
    /// the requested type, a `ConstraintViolationException` is thrown. If the
    /// implementation does not support dynamic re-binding, an
    /// `UnsupportedRepositoryException` is thrown if the type parameter is
    /// present and different from the current type.
    ///
    /// If no explicit type is given, then the type is derived from the value.
    /// (First value in case of multi-valued property.) If the node type
    /// allows the type of the parameter, this property changes its type to
    /// the type of the value. Otherwise, a conversion of the value should be
    /// attempted.
    ///
    /// If value is of type `PropertyInterface`, the value of the property is
    /// copied into this property. (If type is set, the property value is
    /// converted into this type, otherwise the type of the property is used
    /// as in the case of no explicit type). This can be used to copy a binary
    /// from one property into another without getting the stream. The
    /// implementation should take care to detect the case and copy the binary
    /// data directly in the backend for optimal performance.
    ///
    /// The type detection follows `PropertyType::determineType`. Thus,
    /// passing a Node object without an explicit type (REFERENCE or
    /// WEAKREFERENCE) will create a REFERENCE property. If the specified node
    /// is not referenceable, a `ValueFormatException` is thrown.
    ///
    /// To create a PATH property with a reference to an other property, you
    /// can call `setValue` with the return value of `getPath` called on the
    /// other property and the PATH type constant. Passing the property itself
    /// and the PATH type will convert the `*value*` of the property to a
    /// path.
    ///
    /// When assigning a stream resource to write a binary property, the
    /// client application must leave the stream alone afterwards. The PHPCR
    /// implementation is responsible for closing it after saving.
    ///
    /// This method is a session-write and therefore requires a save to
    /// dispatch the change.
    ///
    /// If value is an array: If this property is not multi-valued then a
    /// `ValueFormatException` is thrown immediately.
    ///
    /// PHPCR Note: The Java API defines this method with multiple differing
    /// signatures. PHPCR Note: Because we removed the Value interface, this
    /// method replaces `ValueFactory::createValue`.
    ///
    /// - `value`: The value to set
    /// - `type`: Type request for the property, optional. Must be a constant
    ///   from `PropertyType`
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if the type or format of the specified value
    ///   is incompatible with the type of this property
    /// - `VersionException`: if this property belongs to a node that is
    ///   read-only due to a checked-in node and this implementation performs
    ///   this validation immediately
    /// - `LockException`: if a lock prevents the setting of the value and
    ///   this implementation performs this validation immediately
    /// - `ConstraintViolationException`: if the change would violate a
    ///   node-type or other constraint and this implementation performs this
    ///   validation immediately
    /// - `UnsupportedRepositoryOperationException`: if the type parameter is
    ///   set and different from the current type and this implementation does
    ///   not support dynamic re-binding
    /// - `InvalidArgumentException`: if the specified `DateTime` value cannot
    ///   be expressed in the ISO 8601-based format defined in the JCR 2.0
    ///   specification and the implementation does not support dates
    ///   incompatible with that format.
    /// - `RepositoryException`: if another error occurs
    fn set_value(&self, value: &Value, r#type: Option<i64>) -> Result<(), Thrown>;

    /// Appends a value to a multi-value property.
    ///
    /// It is added at the end of the list.
    ///
    /// PHPCR Note: This is a new method not found in Java JCR. In PHP
    /// appending to strings is easy and this is more convenient than getting
    /// the property and appending to the array and setting again.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if the property is not multi-value
    fn add_value(&self, value: &Value) -> Result<(), Thrown>;

    /// Get the value in format default for the `PropertyType` of this
    /// property.
    ///
    /// In case of a (WEAK)REFERENCE, the node is dereferenced and returned.
    /// For all other cases including PATH, the value is returned as is. If
    /// you want to dereference a PATH to a property or node, you need to
    /// explicitly call `getNode()` resp. `getProperty()`.
    ///
    /// PHPCR Note: We dropped the Value interface as its unnecessary with
    /// weak typing.
    ///
    /// Returns value of this property, or array in case of multi-value.
    fn get_value(&self) -> Result<Value, Thrown>;

    /// Returns a String representation of the value of this property.
    ///
    /// Returns a string representation of the value of this property, or an
    /// array of string for multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if conversion to a String is not possible
    /// - `RepositoryException`: if another error occurs
    fn get_string(&self) -> Result<OneOrMany<PhpString>, Thrown>;

    /// Returns a Binary representation of the value of this property.
    ///
    /// The Binary object in turn provides methods to access the binary data
    /// itself. Uses the standard conversion to binary (see JCR
    /// specification).
    ///
    /// Returns A stream resource if the underlying binary.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if another error occurs
    fn get_binary(&self) -> Result<OneOrMany<Resource>, Thrown>;

    /// Returns an integer representation of the value of this property.
    ///
    /// Returns an integer representation of the value of this property, or an
    /// array of integer for multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if conversion to integer is not possible
    /// - `RepositoryException`: if another error occurs
    fn get_long(&self) -> Result<OneOrMany<i64>, Thrown>;

    /// Returns a float representation of the value of this property.
    ///
    /// Returns a float representation of the value of this property, or an
    /// array of float for multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if conversion to a double is not possible
    /// - `RepositoryException`: if another error occurs
    fn get_double(&self) -> Result<OneOrMany<f64>, Thrown>;

    /// Returns an arbitrary precision number (encoded as string)
    /// representation of this value (a `BigDecimal` in Java).
    ///
    /// The string must be encoded with the C locale because of
    /// <http://bugs.php.net/bug.php?id=16532>
    ///
    /// Returns a string representation of the value of this property, or an
    /// array of strings for multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if conversion to a number string is not
    ///   possible
    /// - `RepositoryException`: if another error occurs
    fn get_decimal(&self) -> Result<OneOrMany<PhpString>, Thrown>;

    /// Returns a `DateTime` representation of the value of this property.
    ///
    /// The object returned is a copy of the stored value, so changes to it
    /// are not reflected in internal storage.
    ///
    /// Returns a date representation of the value of this property, or an
    /// array of `DateTime` for multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if conversion to `\DateTime` is not possible
    /// - `RepositoryException`: if another error occurs
    fn get_date(&self) -> Result<OneOrMany<Value>, Thrown>;

    /// Returns a boolean representation of the value of this property.
    ///
    /// PHP `Note:Keep` in mind that according to the specification, not all
    /// property types can be converted to boolean. Most actually can not be
    /// converted. If you want to know if a value is empty in the PHP sense,
    /// use `getString()` and do your checks on the string.
    ///
    /// Returns a boolean representation of the value of this property, or an
    /// array of boolean for multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if conversion to a boolean is not possible
    /// - `RepositoryException`: if another error occurs
    fn get_boolean(&self) -> Result<OneOrMany<bool>, Thrown>;

    /// Gets the node the property refers to by its type.
    ///
    /// If this property is of type REFERENCE, WEAKREFERENCE or PATH (or
    /// convertible to one of these types) this method returns the Node to
    /// which this property refers. If this property is of type PATH and it
    /// contains a relative path, it is interpreted relative to the parent
    /// node of this property. For example "." refers to the parent node
    /// itself, ".." to the parent of the parent node and "foo" to a sibling
    /// node of this property.
    ///
    /// If you do not want to dereference the nodes yet, you can use
    /// `getString` to get the unique ids and use the
    /// `SessionInterface::getNodeByIdentifier` as all referenced nodes are
    /// referencable and thus must have a uuid. If its a PATH property, you
    /// will need the node of this property and use `getNodes` to get the
    /// nodes with relative or absolute path.
    ///
    /// Returns the referenced Node, or an array of Nodes for multi-valued
    /// properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if this property cannot be converted to a
    ///   referring type (REFERENCE, WEAKREFERENCE or PATH) or if this
    ///   property is a referring type but is currently part of the frozen
    ///   state of a version in version storage
    /// - `ItemNotFoundException`: If this property is of type PATH or
    ///   WEAKREFERENCE and no target node accessible by the current Session
    ///   exists in this workspace. Note that this applies even if the
    ///   property is a PATH and a property exists at the specified location.
    ///   To dereference to a target property (as opposed to a target node),
    ///   the method `PropertyInterface::getProperty()` is used.
    /// - `RepositoryException`: if another error occurs
    fn get_node(&self) -> Result<OneOrMany<Arc<dyn NodeInterface>>, Thrown>;

    /// Gets the property the property refers to by its type.
    ///
    /// If this property is of type PATH (or convertible to this type) this
    /// method returns the Property to which this property refers. If this
    /// property contains a relative path, it is interpreted relative to the
    /// parent node of this property. Therefore, when resolving such a
    /// relative path, the segment "." refers to the parent node itself, ".."
    /// to the parent of the parent node and "foo" to a sibling property of
    /// this property or this property itself.
    ///
    /// For example, if this property is located at `/a/b/c` and it has a
    /// value of "../d" then this method will return the property at `/a/d` if
    /// such exists.
    ///
    /// Returns the referenced property, or an array of properties for
    /// multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `ValueFormatException`: if this property cannot be converted to a
    ///   PATH or if this property is a referring type but is currently part
    ///   of the frozen state of a version in version storage
    /// - `ItemNotFoundException`: If no property accessible by the current
    ///   Session exists in this workspace at the specified path. Note that
    ///   this applies even if a node exists at the specified location. To
    ///   dereference to a target node, the method
    ///   `PropertyInterface::getNode()` is used.
    /// - `RepositoryException`: if another error occurs
    fn get_property(&self) -> Result<OneOrMany<Arc<dyn PropertyInterface>>, Thrown>;

    /// Returns the length(s) of the value(s) of this property.
    ///
    /// For a BINARY property, `getLength` returns the number of bytes. For
    /// other property types, `getLength` returns the same value that would be
    /// returned by calling `strlen()` on the value when it has been converted
    /// to a STRING according to standard JCR property type conversion.
    ///
    /// Returns -1 if the implementation cannot determine the length.
    ///
    /// For multi-valuedproperties, the same rules apply, but returns an array
    /// of lengths with the same order as the values have in `getValue`.
    ///
    /// Returns the length of this value, or an array of lengths for
    /// multi-valued properties.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_length(&self) -> Result<OneOrMany<i64>, Thrown>;

    /// Returns the property definition that applies to this property.
    ///
    /// In some cases there may appear to be more than one definition that
    /// could apply to this node. However, it is assumed that upon creation or
    /// change of this property, a single particular definition is chosen by
    /// the implementation. It is that definition that this method returns.
    /// How this governing definition is selected upon property creation or
    /// change from among others which may have been applicable is an
    /// implementation issue and is not covered by this specification.
    ///
    /// Returns a `PropertyDefinition` object.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_definition(&self) -> Result<Arc<dyn PropertyDefinitionInterface>, Thrown>;

    /// Returns the type of this Property.
    ///
    /// Following property types are available:
    ///
    /// - `PropertyType::STRING`
    /// - `PropertyType::BINARY`
    /// - `PropertyType::DATE`
    /// - `PropertyType::DOUBLE`
    /// - `PropertyType::LONG`
    /// - `PropertyType::BOOLEAN`
    /// - `PropertyType::NAME`
    /// - `PropertyType::PATH`
    /// - `PropertyType::REFERENCE`
    /// - `PropertyType::WEAKREFERENCE`
    /// - `PropertyType::URI`
    ///
    /// The type returned is that which was set at property creation. Note
    /// that for some property p, the type returned by `$p->getType()` will
    /// differ from the type returned by
    /// `$p->getDefinition()->getRequiredType()` only in the case where the
    /// latter returns UNDEFINED. The type of a property instance is never
    /// UNDEFINED (it must always have some actual type).
    ///
    /// Returns the numerical representation of a property type.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_type(&self) -> Result<i64, Thrown>;

    /// Determines if the current property is multi-valued.
    ///
    /// Returns true if this property is multi-valued and false if this
    /// property is single-valued.
    ///
    /// Returns true if this property is multi-valued; false otherwise.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn is_multiple(&self) -> Result<bool, Thrown>;

    /// `foreach` over the object: the values of the property (one for a
    /// single value).
    fn get_iterator(&self) -> Result<Iter<Value>, Thrown>;
}
