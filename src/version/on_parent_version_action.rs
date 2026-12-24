//! `PHPCR\Version\OnParentVersionAction`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Version/OnParentVersionAction.php

use php2rs_compatibility_tools::value::Thrown;

/// The possible actions specified by the `onParentVersion` attribute in a
/// property definition within a node type definition.
#[derive(Debug)]
pub struct OnParentVersionAction;

const ACTIONS: [(i64, &str); 6] = [
    (
        OnParentVersionAction::COPY,
        OnParentVersionAction::ACTIONNAME_COPY,
    ),
    (
        OnParentVersionAction::VERSION,
        OnParentVersionAction::ACTIONNAME_VERSION,
    ),
    (
        OnParentVersionAction::INITIALIZE,
        OnParentVersionAction::ACTIONNAME_INITIALIZE,
    ),
    (
        OnParentVersionAction::COMPUTE,
        OnParentVersionAction::ACTIONNAME_COMPUTE,
    ),
    (
        OnParentVersionAction::IGNORE,
        OnParentVersionAction::ACTIONNAME_IGNORE,
    ),
    (
        OnParentVersionAction::ABORT,
        OnParentVersionAction::ACTIONNAME_ABORT,
    ),
];

impl OnParentVersionAction {
    /// The COPY action constant.
    pub const COPY: i64 = 1;

    /// The VERSION action constant.
    pub const VERSION: i64 = 2;

    /// The INITIALIZE action constant.
    pub const INITIALIZE: i64 = 3;

    /// The COMPUTE action constant.
    pub const COMPUTE: i64 = 4;

    /// The IGNORE action constant.
    pub const IGNORE: i64 = 5;

    /// The ABORT action constant.
    pub const ABORT: i64 = 6;

    /// The name of the COPY on-version action, as used in serialization.
    pub const ACTIONNAME_COPY: &str = "COPY";

    /// The name of the VERSION on-version action, as used in serialization.
    pub const ACTIONNAME_VERSION: &str = "VERSION";

    /// The name of the INITIALIZE on-version action, as used in serialization.
    pub const ACTIONNAME_INITIALIZE: &str = "INITIALIZE";

    /// The name of the COMPUTE on-version action, as used in serialization.
    pub const ACTIONNAME_COMPUTE: &str = "COMPUTE";

    /// The name of the IGNORE on-version action, as used in serialization.
    pub const ACTIONNAME_IGNORE: &str = "IGNORE";

    /// The name of the ABORT on-version action, as used in serialization.
    pub const ACTIONNAME_ABORT: &str = "ABORT";

    /// Returns the name of the specified `action`, as used in
    /// serialization.
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if action is not a valid
    ///   on-parent-version action
    pub fn name_from_value(action: i64) -> Result<&'static str, Thrown> {
        ACTIONS
            .iter()
            .find(|(value, _)| *value == action)
            .map(|(_, name)| *name)
            .ok_or_else(|| {
                invalid_argument(format!("Unknown action ({action}) given."), 1_257_170_242)
            })
    }

    /// Returns the numeric constant value of the on-parent-version action
    /// with the specified name.
    ///
    /// # Errors
    ///
    /// - `InvalidArgumentException`: if name is not a valid
    ///   on-parent-version action name
    pub fn value_from_name(name: &str) -> Result<i64, Thrown> {
        ACTIONS
            .iter()
            .find(|(_, action_name)| *action_name == name)
            .map(|(value, _)| *value)
            .ok_or_else(|| invalid_argument(format!("Unknown name ({name}) given."), 1_257_170_243))
    }
}

fn invalid_argument(message: String, code: i64) -> Thrown {
    Thrown::new("InvalidArgumentException", message, code)
}
