//! Upstream: phpcr/phpcr tests/PHPCR/Tests/GuestCredentialsTest.php

#![expect(non_snake_case, reason = "the tests keep the names of upstream")]

use std::any::Any;
use std::sync::Arc;

use php2rs_phpcr_phpcr::{CredentialsInterface, GuestCredentials};

#[test]
fn testGuestCredentials() {
    let credentials: Arc<dyn CredentialsInterface> = Arc::new(GuestCredentials);
    assert!((credentials.as_ref() as &dyn Any).is::<GuestCredentials>());
}
