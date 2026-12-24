//! `PHPCR\Transaction\UserTransactionInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Transaction/UserTransactionInterface.php

use std::any::Any;
use std::fmt;

use php2rs_compatibility_tools::value::Thrown;

/// As there is no transaction standard in PHP this interface provides a
/// transaction interface similar to the Java Transaction API (JTA).
///
/// You can acquire the transaction manager from a session supporting
/// transactions with `\PHPCR\SessionInterface::getTransactionManager()`
///
/// A transaction is started with `begin()` and only permanently persisted if
/// `commit()` is called. If `commit()` is not called until timeout, the
/// lifetime of your php script or if `rollback()` is called explicitly, no
/// changes are persisted.
///
/// Remember that session changes are never persisted before you call
/// `$session->save()`. Transactions are only necessary if you want to be able
/// to rollback over more than one save operation.
///
/// The usage looks like
///
/// ```php
/// $tm = $session->getTransactionManager();
/// $tm->begin();
/// // do stuff with the session
/// $session->save();
/// // do more stuff
/// if (problem) {
///     $tm->rollback();
/// } else {
///     $session->save();
///     $tm->commit();
/// }
/// ```
///
/// A transaction manager might support nested transactions, meaning you can
/// call `begin()` repeatedly without `commit()` in between (but have to
/// commit every transaction you started).
///
/// Remember that in the context of PHPCR, the rollback operation will only
/// reset the transaction but keep the current session changes. If you want to
/// get rid of them too, use `\PHPCR\SessionInterface::refresh()`
pub trait UserTransactionInterface: Any + fmt::Debug + Send + Sync {
    /// Begin new transaction associated with current session.
    ///
    /// # Errors
    ///
    /// - `UnsupportedRepositoryOperationException`: thrown if a transaction
    ///   is already started and the transaction implementation or backend
    ///   does not support nested transactions
    /// - `RepositoryException`: thrown if the transaction implementation
    ///   encounters an unexpected error condition
    fn begin(&self) -> Result<(), Thrown>;

    /// Commit the transaction associated with the current session to store it
    /// persistently.
    ///
    /// # Errors
    ///
    /// - `RollbackException`: thrown to indicate that the transaction has
    ///   been rolled back rather than committed
    /// - `AccessDeniedException`: thrown to indicate that the session is not
    ///   allowed to commit the transaction
    /// - `LogicException`: thrown if the current session is not associated
    ///   with a transaction
    /// - `RepositoryException`: thrown if the transaction implementation
    ///   encounters an unexpected error condition
    fn commit(&self) -> Result<(), Thrown>;

    /// Obtain the status if the current session is inside of a transaction or
    /// not.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: thrown if the transaction implementation
    ///   encounters an unexpected error condition
    fn in_transaction(&self) -> Result<bool, Thrown>;

    /// Rollback the transaction associated with the current session.
    ///
    /// # Errors
    ///
    /// - `AccessDeniedException`: thrown to indicate that the application is
    ///   not allowed to roll back the transaction
    /// - `LogicException`: thrown if the current session is not associated
    ///   with a transaction
    /// - `RepositoryException`: thrown if the transaction implementation
    ///   encounters an unexpected error condition
    fn rollback(&self) -> Result<(), Thrown>;

    /// Set a timeout for the transaction.
    ///
    /// Modify the timeout value that is associated with transactions started
    /// by the current application with the `begin()` method. If not
    /// explicitly set, the transaction service uses some default value for
    /// the transaction timeout.
    ///
    /// - `seconds`: The value of the timeout in seconds. If the value is
    ///   zero, the transaction service restores the default value. If the
    ///   value is negative a `RepositoryException` is thrown.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: thrown if the transaction implementation
    ///   encounters an unexpected error condition
    fn set_transaction_timeout(&self, seconds: i64) -> Result<(), Thrown>;
}
