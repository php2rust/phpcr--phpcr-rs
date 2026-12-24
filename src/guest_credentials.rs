//! `PHPCR\GuestCredentials`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/GuestCredentials.php

use crate::CredentialsInterface;

/// `GuestCredentials` implements the `Credentials` interface and represents
/// guest user credentials.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GuestCredentials;

impl CredentialsInterface for GuestCredentials {}
