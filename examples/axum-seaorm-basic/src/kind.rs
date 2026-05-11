//! Application resource kinds.

use cadra::id::ResourceKind;
use cadra_macros::CadraResourceKind;

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, CadraResourceKind)]
#[allow(dead_code)]
pub enum AppResourceKind {
    #[cadra(prefix = "usr", object = "user")]
    #[default]
    User,
    #[cadra(prefix = "org", object = "organization")]
    Organization,
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct UserKind;
impl ResourceKind for UserKind {
    fn prefix(&self) -> &'static str {
        "usr"
    }
    fn object(&self) -> &'static str {
        "user"
    }
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct OrgKind;
impl ResourceKind for OrgKind {
    fn prefix(&self) -> &'static str {
        "org"
    }
    fn object(&self) -> &'static str {
        "organization"
    }
}
