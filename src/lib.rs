//! Port of phpcr/phpcr 2.1.14: the interfaces of the PHP Content
//! Repository (JSR-283, JCR 2.0), its exceptions, and the classes
//! `PropertyType`, `OnParentVersionAction`, `SimpleCredentials` and
//! `GuestCredentials`.
//!
//! PHP interfaces are traits over shared objects (`Arc<dyn Trait>`, with
//! `&self` methods), and the constants of an interface are in its module
//! ([`node_type::node_type_interface::NT_FILE`]). Values are
//! `php_value::Value`s and what PHP throws is a `php_value::Thrown`; its
//! class is one of the exceptions here ([`ExceptionClass`]). See
//! `docs/port.md` for the contract.
//!
//! PHPCR source copyright (c) 2013 Liip and others; distributed under the
//! MIT licence and the Apache License 2.0.
//!
//! ```
//! use php2rs_phpcr_phpcr::{ExceptionClass, ItemNotFoundException, PropertyType, RepositoryException};
//! use php2rs_compatibility_tools::value::Value;
//!
//! let date = PropertyType::determine_type(&Value::from("2010-03-17T16:05:13"), false).unwrap();
//! assert_eq!(date, PropertyType::DATE);
//! assert_eq!(PropertyType::name_from_value(date).unwrap(), "Date");
//!
//! let thrown = ItemNotFoundException::thrown("No item at /a");
//! assert!(RepositoryException::is_class_of(&thrown));
//! ```
//!
//! Upstream: none

#![forbid(unsafe_code)]

#[cfg(doctest)]
#[doc = include_str!("../docs/port.md")]
struct PortExample;

mod access_denied_exception;
mod configuration_exception;
mod credentials_interface;
pub mod exception;
mod filter;
mod guest_credentials;
pub mod import_uuid_behavior_interface;
mod invalid_item_state_exception;
mod invalid_lifecycle_transition_exception;
mod invalid_serialized_data_exception;
mod item;
mod item_exists_exception;
mod item_interface;
mod item_not_found_exception;
mod item_visitor_interface;
mod iter;
pub mod lock;
mod login_exception;
mod merge_exception;
#[cfg(feature = "mocks")]
pub mod mocks;
mod namespace_exception;
pub mod namespace_registry_interface;
mod no_such_workspace_exception;
pub mod node_interface;
pub mod node_type;
mod node_value;
pub mod observation;
mod one_or_many;
mod path_not_found_exception;
pub mod php;
pub mod poison;
pub mod property_interface;
mod property_type;
pub mod query;
mod referential_integrity_exception;
mod repository_exception;
mod repository_factory_interface;
pub mod repository_interface;
mod repository_manager_interface;
pub mod retention;
pub mod security;
pub mod session_interface;
mod simple_credentials;
pub mod transaction;
mod unsupported_repository_operation_exception;
mod value_format_exception;
pub mod version;
pub mod workspace_interface;

pub use access_denied_exception::AccessDeniedException;
pub use configuration_exception::ConfigurationException;
pub use credentials_interface::CredentialsInterface;
pub use exception::ExceptionClass;
pub use filter::Filter;
pub use guest_credentials::GuestCredentials;
pub use invalid_item_state_exception::InvalidItemStateException;
pub use invalid_lifecycle_transition_exception::InvalidLifecycleTransitionException;
pub use invalid_serialized_data_exception::InvalidSerializedDataException;
pub use item::Item;
pub use item_exists_exception::ItemExistsException;
pub use item_interface::ItemInterface;
pub use item_not_found_exception::ItemNotFoundException;
pub use item_visitor_interface::ItemVisitorInterface;
pub use iter::{Iter, NamedIter, items, named_items};
pub use login_exception::LoginException;
pub use merge_exception::MergeException;
pub use namespace_exception::NamespaceException;
pub use namespace_registry_interface::NamespaceRegistryInterface;
pub use no_such_workspace_exception::NoSuchWorkspaceException;
pub use node_interface::NodeInterface;
pub use node_value::{node_of, node_value, property_of, property_value};
pub use one_or_many::OneOrMany;
pub use path_not_found_exception::PathNotFoundException;
pub use property_interface::PropertyInterface;
pub use property_type::PropertyType;
pub use referential_integrity_exception::ReferentialIntegrityException;
pub use repository_exception::RepositoryException;
pub use repository_factory_interface::RepositoryFactoryInterface;
pub use repository_interface::RepositoryInterface;
pub use repository_manager_interface::RepositoryManagerInterface;
pub use session_interface::SessionInterface;
pub use simple_credentials::SimpleCredentials;
pub use unsupported_repository_operation_exception::UnsupportedRepositoryOperationException;
pub use value_format_exception::ValueFormatException;
pub use workspace_interface::WorkspaceInterface;
