//! Integration tests for `#[derive(CadraResourceKind)]`.

use cadra_id::{encode, decode_expected, PublicIdError, ResourceKind};
use cadra_macros::CadraResourceKind;
use uuid::Uuid;

#[derive(Copy, Clone, Debug, Eq, PartialEq, CadraResourceKind)]
enum AppKind {
    #[cadra(prefix = "usr", object = "user")]
    User,
    #[cadra(prefix = "org", object = "organization")]
    Organization,
    #[cadra(prefix = "tsk", object = "task")]
    Task,
}

#[test]
fn prefix_and_object() {
    assert_eq!(AppKind::User.prefix(), "usr");
    assert_eq!(AppKind::User.object(), "user");
    assert_eq!(AppKind::Organization.prefix(), "org");
    assert_eq!(AppKind::Organization.object(), "organization");
    assert_eq!(AppKind::Task.prefix(), "tsk");
}

#[test]
fn from_prefix_lookup() {
    assert_eq!(AppKind::from_prefix("usr"), Some(AppKind::User));
    assert_eq!(AppKind::from_prefix("org"), Some(AppKind::Organization));
    assert_eq!(AppKind::from_prefix("tsk"), Some(AppKind::Task));
    assert_eq!(AppKind::from_prefix("nope"), None);
}

#[test]
fn all_resource_kinds_contains_each() {
    assert_eq!(AppKind::ALL_RESOURCE_KINDS.len(), 3);
    assert!(AppKind::ALL_RESOURCE_KINDS.contains(&AppKind::User));
    assert!(AppKind::ALL_RESOURCE_KINDS.contains(&AppKind::Organization));
    assert!(AppKind::ALL_RESOURCE_KINDS.contains(&AppKind::Task));
}

#[test]
fn roundtrip_via_cadra_id() {
    let uuid = Uuid::nil();
    let wire = encode(AppKind::User, uuid);
    assert!(wire.starts_with("usr_"));
    let back = decode_expected(&wire, AppKind::User).unwrap();
    assert_eq!(back, uuid);
}

#[test]
fn wrong_kind_via_decode_expected() {
    let wire = encode(AppKind::User, Uuid::nil());
    let err = decode_expected(&wire, AppKind::Organization).unwrap_err();
    assert!(matches!(err, PublicIdError::WrongKind { .. }));
}
