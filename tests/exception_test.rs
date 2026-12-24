//! The exception classes have the parents that PHP gives them
//! (`exceptions` in `tests/data/phpcr.json`).
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::lock::LockException;
use php2rs_phpcr_phpcr::node_type::{
    ConstraintViolationException, InvalidNodeTypeDefinitionException, NoSuchNodeTypeException,
    NodeTypeExistsException,
};
use php2rs_phpcr_phpcr::query::InvalidQueryException;
use php2rs_phpcr_phpcr::security::AccessControlException;
use php2rs_phpcr_phpcr::transaction::RollbackException;
use php2rs_phpcr_phpcr::version::{
    ActivityViolationException, LabelExistsVersionException, VersionException,
};
use php2rs_phpcr_phpcr::{
    AccessDeniedException, ConfigurationException, ExceptionClass, InvalidItemStateException,
    InvalidLifecycleTransitionException, InvalidSerializedDataException, ItemExistsException,
    ItemNotFoundException, LoginException, MergeException, NamespaceException,
    NoSuchWorkspaceException, PathNotFoundException, ReferentialIntegrityException,
    RepositoryException, UnsupportedRepositoryOperationException, ValueFormatException, exception,
};
use serde_json::Value as Json;

fn check<T: ExceptionClass>(recorded: &Json, checked: &mut usize) {
    let mut class = T::CLASS.to_owned();
    assert_eq!(T::thrown("message").class, class);
    for parent in recorded[T::CLASS].as_array().unwrap() {
        let parent = parent.as_str().unwrap();
        assert!(exception::is_a(&class, parent), "{class} extends {parent}");
        assert!(!exception::is_a(parent, &class), "{parent} extends {class}");
        if class == T::CLASS {
            assert_eq!(T::PARENT, parent);
        }
        parent.clone_into(&mut class);
    }
    *checked += 1;
}

#[test]
fn the_exceptions_have_the_parents_of_php() {
    let data: Json = serde_json::from_str(include_str!("data/phpcr.json")).unwrap();
    let recorded = &data["exceptions"];
    let mut checked = 0;
    check::<AccessDeniedException>(recorded, &mut checked);
    check::<ConfigurationException>(recorded, &mut checked);
    check::<InvalidItemStateException>(recorded, &mut checked);
    check::<InvalidLifecycleTransitionException>(recorded, &mut checked);
    check::<InvalidSerializedDataException>(recorded, &mut checked);
    check::<ItemExistsException>(recorded, &mut checked);
    check::<ItemNotFoundException>(recorded, &mut checked);
    check::<LockException>(recorded, &mut checked);
    check::<LoginException>(recorded, &mut checked);
    check::<MergeException>(recorded, &mut checked);
    check::<NamespaceException>(recorded, &mut checked);
    check::<NoSuchWorkspaceException>(recorded, &mut checked);
    check::<ConstraintViolationException>(recorded, &mut checked);
    check::<InvalidNodeTypeDefinitionException>(recorded, &mut checked);
    check::<NoSuchNodeTypeException>(recorded, &mut checked);
    check::<NodeTypeExistsException>(recorded, &mut checked);
    check::<PathNotFoundException>(recorded, &mut checked);
    check::<InvalidQueryException>(recorded, &mut checked);
    check::<ReferentialIntegrityException>(recorded, &mut checked);
    check::<RepositoryException>(recorded, &mut checked);
    check::<AccessControlException>(recorded, &mut checked);
    check::<RollbackException>(recorded, &mut checked);
    check::<UnsupportedRepositoryOperationException>(recorded, &mut checked);
    check::<ValueFormatException>(recorded, &mut checked);
    check::<ActivityViolationException>(recorded, &mut checked);
    check::<LabelExistsVersionException>(recorded, &mut checked);
    check::<VersionException>(recorded, &mut checked);
    assert_eq!(checked, recorded.as_object().unwrap().len());
}

#[test]
fn a_registered_class_is_caught_as_its_parents() {
    exception::register("App\\MissingPage", "PHPCR\\PathNotFoundException");
    let thrown = Thrown::new("App\\MissingPage", "gone", 0);
    assert!(PathNotFoundException::is_class_of(&thrown));
    assert!(RepositoryException::is_class_of(&thrown));
    assert!(!ItemNotFoundException::is_class_of(&thrown));
}

#[test]
fn a_lock_exception_has_the_path_of_the_node() {
    let thrown = LockException::at_node("locked", 3, Some("/a/b"));
    assert_eq!(
        (thrown.message.as_bytes(), thrown.code),
        (&b"locked"[..], 3)
    );
    assert_eq!(
        LockException::get_failure_node_path(&thrown).as_deref(),
        Some("/a/b")
    );
    let thrown = LockException::at_node("locked", 0, None);
    assert_eq!(LockException::get_failure_node_path(&thrown), None);
}
