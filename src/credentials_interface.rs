//! `PHPCR\CredentialsInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/CredentialsInterface.php

use std::any::Any;
use std::fmt;

/// Interface for all credentials that may be passed to the
/// `Repository::login()` method.
///
/// Serves as a marker interface that all repositories must implement when
/// providing a credentials class. See `SimpleCredentials` and
/// `GuestCredentials` for examples of such a class.
pub trait CredentialsInterface: Any + fmt::Debug + Send + Sync {}
