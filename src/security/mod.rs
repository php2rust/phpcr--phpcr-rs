//! `PHPCR\Security`.
//!
//! Upstream: none

mod access_control_entry_interface;
mod access_control_exception;
mod access_control_list_interface;
mod access_control_manager_interface;
mod access_control_policy_interface;
mod named_access_control_policy_interface;
mod principal_interface;
pub mod privilege_interface;

pub use access_control_entry_interface::AccessControlEntryInterface;
pub use access_control_exception::AccessControlException;
pub use access_control_list_interface::AccessControlListInterface;
pub use access_control_manager_interface::AccessControlManagerInterface;
pub use access_control_policy_interface::AccessControlPolicyInterface;
pub use named_access_control_policy_interface::NamedAccessControlPolicyInterface;
pub use principal_interface::PrincipalInterface;
pub use privilege_interface::PrivilegeInterface;
