//! `PHPCR\Lock\LockManagerInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Lock/LockManagerInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::iter::Iter;
use crate::lock::{LockInfoInterface, LockInterface};

/// This interface encapsulates methods for the management of locks.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. `LockManager` has to implement either `\IteratorAggregate` or
/// `\Iterator`. The iterator is equivalent to `getLockTokens()` returning a
/// list of all locks. The iterator keys have no significant meaning.
pub trait LockManagerInterface: Any + fmt::Debug + Send + Sync {
    /// Adds the specified lock token to the current Session.
    ///
    /// Holding a lock token makes the current Session the owner of the lock
    /// specified by that particular lock token.
    ///
    /// - `lock_token`: a lock token (a string)
    ///
    /// # Errors
    ///
    /// - `LockException`: if the specified lock token is already held by
    ///   another Session and the implementation does not support simultaneous
    ///   ownership of open-scoped locks
    /// - `RepositoryException`: if another error occurs
    fn add_lock_token(&self, lock_token: &str) -> Result<(), Thrown>;

    /// Returns the Lock object that applies to the node at the specified
    /// `absPath`.
    ///
    /// This may be either a lock on that node itself or a deep lock on a node
    /// above that node.
    ///
    /// - `abs_path`: absolute path of node for which to obtain the lock
    ///
    /// Returns the applicable Lock object.
    ///
    /// # Errors
    ///
    /// - `LockException`: if no lock applies to this node
    /// - `AccessDeniedException`: if the current session does not have
    ///   sufficient access to get the lock
    /// - `PathNotFoundException`: if no node is found at `$absPath`
    /// - `RepositoryException`: if another error occurs
    fn get_lock(&self, abs_path: &str) -> Result<Arc<dyn LockInterface>, Thrown>;

    /// Gets the list of previously registered tokens.
    ///
    /// Returns an array containing all lock tokens currently held by the
    /// current Session. Note that any such tokens will represent open-scoped
    /// locks, since session-scoped locks do not have tokens.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_lock_tokens(&self) -> Result<Vec<String>, Thrown>;

    /// Determines if the node identified by the passed path holds a lock.
    ///
    /// Returns true if the node at `absPath` holds a lock; otherwise returns
    /// false. To hold a lock means that this node has actually had a lock
    /// placed on it specifically, as opposed to just having a lock apply to
    /// it due to a deep lock held by a node above.
    ///
    /// - `abs_path`: the absolute path of node to be checked
    ///
    /// Returns true, if the node identified by the given path holds a lock,
    /// else false.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node is found at `$absPath`
    /// - `RepositoryException`: if an error occurs
    fn holds_lock(&self, abs_path: &str) -> Result<bool, Thrown>;

    /// Places a lock on the node at `absPath`.
    ///
    /// If successful, the node is said to hold the lock.
    ///
    /// If `isDeep` is true then the lock applies to the specified node and
    /// all its descendant nodes; if false, the lock applies only to the
    /// specified node. On a successful lock, the `jcr:lockIsDeep` property of
    /// the locked node is set to this value.
    ///
    /// If `isSessionScoped` is true then this lock will expire upon the
    /// expiration of the current session (either through an automatic or
    /// explicit `SessionInterface::logout()`); if false, this lock does not
    /// expire until it is explicitly unlocked, it times out, or it is
    /// automatically unlocked due to a implementation-specific limitation.
    ///
    /// The timeout parameter specifies the number of seconds until the lock
    /// times out (if it is not refreshed with `LockInterface::refresh()` in
    /// the meantime). An implementation may use this information as a hint or
    /// ignore it altogether. Clients can discover the actual timeout by
    /// inspecting the returned Lock object.
    ///
    /// The `ownerInfo` parameter can be used to pass a string holding owner
    /// information relevant to the client. An implementation may either use
    /// or ignore this parameter. If it uses the parameter it must set the
    /// `jcr:lockOwner` property of the locked node to this value and return
    /// this value on `LockInterface::getLockOwner()`. If it ignores this
    /// parameter the `jcr:lockOwner` property (and the value returned by
    /// `LockInterface::getLockOwner()`) is set to either the value returned
    /// by `SessionInterface::getUserID()` of the owning session or an
    /// implementation-specific string identifying the owner.
    ///
    /// The method returns a Lock object representing the new lock. If the
    /// lock is open-scoped the returned lock will include a lock token. The
    /// lock token is also automatically added to the set of lock tokens held
    /// by the current session.
    ///
    /// The addition or change of the properties `jcr:lockIsDeep` and
    /// `jcr:lockOwnerare` persisted immediately; there is no need to call
    /// save.
    ///
    /// It is possible to lock a node even if it is checked-in.
    ///
    /// - `abs_path`: The absolute path of node to be locked
    /// - `is_deep`: if true this lock will apply to this node and all its
    ///   descendants; if false, it applies only to this node
    /// - `is_session_scoped`: if true, this lock expires with the current
    ///   session; if false it expires when explicitly or automatically
    ///   unlocked for some other reason
    /// - `timeout_hint`: Desired lock timeout in seconds (servers are free to
    ///   ignore this value); specify `PHP_INT_MAX` for no timeout. If not
    ///   specified, defaults to no timeout.
    /// - `owner_info`: A string containing owner information supplied by the
    ///   client; servers are free to ignore this value. If none is specified,
    ///   the implementation chooses one (i.e. user name of current backend
    ///   authentication credentials)
    ///
    /// Returns a Lock object containing a lock token.
    ///
    /// # Errors
    ///
    /// - `LockException`: if this node is not `mix:lockable` or this node is
    ///   already locked or `isDeep` is true and a descendant node of this
    ///   node already holds a lock
    /// - `AccessDeniedException`: if this session does not have sufficient
    ///   access to lock this node
    /// - `InvalidItemStateException`: if this node has pending unsaved
    ///   changes
    /// - `PathNotFoundException`: if no node is found at `$absPath`
    /// - `RepositoryException`: if another error occurs
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "the parameters that PHPCR specifies"
    )]
    fn lock(
        &self,
        abs_path: &str,
        is_deep: bool,
        is_session_scoped: bool,
        timeout_hint: i64,
        owner_info: Option<&str>,
    ) -> Result<Arc<dyn LockInterface>, Thrown>;

    /// Alternative method to lock with all the options in one configuration
    /// class.
    ///
    /// - `abs_path`: The absolute path of node to be locked
    /// - `lock_info`: configured with the desired characteristics for this
    ///   lock
    ///
    /// Returns a Lock object containing a lock token.
    ///
    /// # Errors
    ///
    /// - `LockException`: if this node is not `mix:lockable` or this node is
    ///   already locked or `isDeep` is true and a descendant node of this
    ///   node already holds a lock
    /// - `AccessDeniedException`: if this session does not have sufficient
    ///   access to lock this node
    /// - `InvalidItemStateException`: if this node has pending unsaved
    ///   changes
    /// - `PathNotFoundException`: if no node is found at `$absPath`
    /// - `RepositoryException`: if another error occurs
    fn lock_with_info(
        &self,
        abs_path: &str,
        lock_info: &Arc<dyn LockInfoInterface>,
    ) -> Result<Arc<dyn LockInterface>, Thrown>;

    /// Determines if the node at `absPath` is locked.
    ///
    /// Returns true if the node at `absPath` is locked either as a result of
    /// a lock held by that node or by a deep lock on a node above that node;
    /// otherwise returns false.
    ///
    /// - `abs_path`: the absolute path of a node to be checked
    ///
    /// Returns true, if the identified node has a lock.
    ///
    /// # Errors
    ///
    /// - `PathNotFoundException`: if no node is found at `$absPath`
    /// - `RepositoryException`: if an error occurs
    fn is_locked(&self, abs_path: &str) -> Result<bool, Thrown>;

    /// Removes the specified lock token from this Session.
    ///
    /// - `lock_token`: - a lock token
    ///
    /// # Errors
    ///
    /// - `LockException`: if the current Session does not hold the specified
    ///   lock token
    /// - `RepositoryException`: if another error occurs
    fn remove_lock_token(&self, lock_token: &str) -> Result<(), Thrown>;

    /// Removes the lock on the node at `absPath`.
    ///
    /// Also removes the properties `jcr:lockOwner` and `jcr:lockIsDeep` from
    /// that node. As well, the corresponding lock token is removed from the
    /// set of lock tokens held by the current Session.
    ///
    /// If the node does not currently hold a lock or holds a lock for which
    /// this Session is not the owner and is not a "lock-superuser", then a
    /// `\PHPCR\Lock\LockException` is thrown.
    ///
    /// Note: However that the system may give permission to a non-owning
    /// session to unlock a lock. Typically such "lock-superuser" capability
    /// is intended to facilitate administrational clean-up of orphaned
    /// open-scoped locks.
    ///
    /// Note that it is possible to unlock a node even if it is checked-in
    /// (the lock-related properties will be changed despite the checked-in
    /// status).
    ///
    /// - `abs_path`: the absolute path of node to be unlocked
    ///
    /// # Errors
    ///
    /// - `LockException`: if this node does not currently hold a lock or
    ///   holds a lock for which this Session does not have the correct lock
    ///   token
    /// - `AccessDeniedException`: if the current session does not have
    ///   permission to unlock this node
    /// - `InvalidItemStateException`: if this node has pending unsaved
    ///   changes
    /// - `PathNotFoundException`: if no node is found at `$absPath`
    /// - `RepositoryException`: if another error occurs
    fn unlock(&self, abs_path: &str) -> Result<(), Thrown>;

    /// Creates a `ockInfo` object that can then be configured and passed to
    /// the method `lockWithInfo`.
    ///
    /// Returns the object instance to be configured.
    fn create_lock_info(&self) -> Result<Arc<dyn LockInfoInterface>, Thrown>;

    /// `foreach` over the object: the lock tokens.
    fn get_iterator(&self) -> Result<Iter<String>, Thrown>;
}
