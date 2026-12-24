//! `PHPCR\Lock`.
//!
//! Upstream: none

mod lock_exception;
mod lock_info_interface;
mod lock_interface;
mod lock_manager_interface;

pub use lock_exception::LockException;
pub use lock_info_interface::LockInfoInterface;
pub use lock_interface::LockInterface;
pub use lock_manager_interface::LockManagerInterface;
