//! `PHPCR\ImportUUIDBehaviorInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/ImportUUIDBehaviorInterface.php

/// When importing remove existing item upon collision.
pub const IMPORT_UUID_COLLISION_REMOVE_EXISTING: i64 = 1;

/// When importing replace existing item upon collision.
pub const IMPORT_UUID_COLLISION_REPLACE_EXISTING: i64 = 2;

/// When importing throw exception upon collision.
pub const IMPORT_UUID_COLLISION_THROW: i64 = 3;

/// When importing create new UUIDs.
pub const IMPORT_UUID_CREATE_NEW: i64 = 0;
