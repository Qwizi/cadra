//! API version bundle for the example app.
//!
//! Two versions:
//!
//! - `2026-01-01` — pre-status era. Responses for `/users/{id}` did NOT include
//!   the `status` field.
//! - `2026-05-01` (HEAD) — `status` was introduced on the user resource.
//!
//! The [`UserStatusDidntExist`] change is registered at `2026-05-01`, meaning a
//! client pinned at `2026-01-01` will see the field stripped from the response
//! by [`cadra::versioning::CadwynLayer`].
//!
//! Apply this bundle by wrapping the API router with
//! [`cadra::versioning::CadwynLayer::new`].

use std::sync::Arc;

use cadra::versioning::{change, VersionBundle};
use cadra_cadwyn::version_change;
use chrono::NaiveDate;

version_change! {
    pub struct UserStatusDidntExist;
    id: "UserStatusDidntExist";
    description: "Field `status` was introduced on user resources in 2026-05-01.";
    field_didnt_exist: "status" => ::serde_json::Value::Null;
}

/// Build the example app's [`VersionBundle`].
pub fn build_bundle() -> Arc<VersionBundle> {
    Arc::new(
        VersionBundle::builder()
            .version(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), [])
            .version(
                NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
                [change(UserStatusDidntExist)],
            )
            .build()
            .expect("static bundle is valid"),
    )
}
