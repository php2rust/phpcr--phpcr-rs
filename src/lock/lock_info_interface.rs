//! `PHPCR\Lock\LockInfoInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Lock/LockInfoInterface.php

use std::any::Any;
use std::fmt;

/// A storage object for lock configuration.
///
/// A blank `LockInfoInterface` is acquired through
/// `LockManagerInterface::createLockInfo()`. The parameters of the `LockInfo`
/// object can then be set by chaining the set methods, since each method
/// returns the same `LockInfoInterface` with the indicated parameter set.
/// Once the object is configured, it is passed (along with the path of the
/// node to be locked) to `LockManagerInterface::lock`. The lock
/// characteristics are defined according to the following parameters:
///
/// - `isDeep`: If true then the lock applies to the specified node and all
///   its descendant nodes; if false, the lock applies only to the specified
///   node. On a successful lock, the `jcr:lockIsDeep` property of the locked
///   node is set to this value.
/// - `isSessionScoped`: If true then the lock will expire upon the expiration
///   of the current session (either through an automatic or explicit
///   Session.logout); if false, the lock does not expire until it is
///   explicitly unlocked, it times out, or it is automatically unlocked due
///   to a implementation-specific limitation. `timeoutHint`: Specifies the
///   number of seconds until the lock times out (if it is not refreshed with
///   Lock.refresh in the meantime). An implementation may use this
///   information as a hint or ignore it altogether. Clients can discover the
///   actual timeout by inspecting the returned Lock object.
/// - `ownerInfo:This` parameter can be used to pass a string holding owner
///   information relevant to the client. An implementation may either use or
///   ignore this parameter. If it uses the parameter it must set the
///   `jcr:lockOwner` property of the locked node to this value and return
///   this value on `Lock.getLockOwner`. If it ignores this parameter the
///   `jcr:lockOwner` property (and the value returned by `Lock.getLockOwner`)
///   is set to either the value returned by `Session.getUserID` of the owning
///   session or an implementation-specific string identifying the owner. .
pub trait LockInfoInterface: Any + fmt::Debug + Send + Sync {
    /// Sets the `isDeep` parameter of the `LockInfo` object.
    ///
    /// If left unset, this parameter defaults to true.
    ///
    /// Returns this object with the `isDeep` parameter set.
    fn set_is_deep(&self, is_deep: bool);

    /// Returns the `isDeep` parameter of the `LockInfo` object.
    fn get_is_deep(&self) -> bool;

    /// Sets the `isSessionScoped` parameter of the `LockInfo` object.
    ///
    /// If left unset, this parameter defaults to false.
    ///
    /// Returns this object with the `isSessionScoped` parameter set.
    fn set_is_session_scoped(&self, is_session_scoped: bool);

    /// Returns the `isSessionScoped` parameter of the `LockInfo` object.
    fn get_is_session_scoped(&self) -> bool;

    /// Sets the `timeoutHint` parameter of the `LockInfo` object.
    ///
    /// If left unset, this parameter defaults to -1, meaning no timeout is
    /// specified.
    ///
    /// Returns this `code>` object with the `timeoutHint` parameter set.
    fn set_timeout_hint(&self, timeout_hint: i64);

    /// Returns the `timeoutHint` parameter of the `LockInfo` object.
    fn get_timeout_hint(&self) -> i64;

    /// Sets the `ownerInfo` parameter of the `LockInfo` object.
    ///
    /// If left unset, this parameter defaults to null, meaning no owner
    /// information is provided.
    ///
    /// Returns this object with the `ownerInfo` parameter set.
    fn set_owner_info(&self, owner_info: &str);

    /// Returns the `ownerInfo` parameter of the `LockInfo` object.
    fn get_owner_info(&self) -> Option<String>;
}
