//! `PHPCR\Version`.
//!
//! Upstream: none

mod activity_violation_exception;
mod label_exists_version_exception;
mod on_parent_version_action;
mod version_exception;
mod version_history_interface;
mod version_interface;
mod version_manager_interface;

pub use activity_violation_exception::ActivityViolationException;
pub use label_exists_version_exception::LabelExistsVersionException;
pub use on_parent_version_action::OnParentVersionAction;
pub use version_exception::VersionException;
pub use version_history_interface::VersionHistoryInterface;
pub use version_interface::VersionInterface;
pub use version_manager_interface::{MergeSource, VersionManagerInterface, VersionSelector};
