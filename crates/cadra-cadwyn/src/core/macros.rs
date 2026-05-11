//! Declarative macros for terse version-change definitions.
//!
//! ```
//! use cadra_cadwyn::{version_change, change, VersionBundle};
//! use chrono::NaiveDate;
//!
//! version_change! {
//!     pub struct RenameCreationDate;
//!     id: "RenameCreationDate";
//!     description: "rename creation_date → created_at";
//!     rename_field: "creation_date" => "created_at";
//! }
//!
//! version_change! {
//!     pub struct InvoiceTaxIdDidntExist;
//!     id: "InvoiceTaxIdDidntExist";
//!     field_didnt_exist: "tax_id" => ::serde_json::Value::Null;
//! }
//!
//! let _bundle = VersionBundle::builder()
//!     .version(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), [])
//!     .version(
//!         NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
//!         [change(RenameCreationDate), change(InvoiceTaxIdDidntExist)],
//!     )
//!     .build()
//!     .unwrap();
//! ```
//!
//! Supported operations (any number, any order):
//!
//! | Form | Forward (request) | Backward (response) |
//! |---|---|---|
//! | `rename_field: "old" => "new"` | rename old→new | rename new→old |
//! | `field_didnt_exist: "name" => default` | insert `name = default` if missing | drop `name` |
//! | `field_existed_before: "name" => default` | drop `name` | insert `name = default` if missing |

/// Define a [`crate::VersionChange`] impl declaratively. See module docs.
#[macro_export]
macro_rules! version_change {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident;
        id: $id:literal;
        $( description: $desc:literal; )?
        $( scope: path = $scope_path:literal $(, methods = [$($scope_method:ident),+ $(,)?])? ; )?
        $( rename_field: $rf_from:literal => $rf_to:literal; )*
        $( field_didnt_exist: $fd_name:literal => $fd_default:expr; )*
        $( field_existed_before: $fe_name:literal => $fe_default:expr; )*
    ) => {
        $(#[$meta])*
        $vis struct $name;

        impl $crate::core::VersionChange for $name {
            fn id(&self) -> &'static str { $id }
            $( fn description(&self) -> &'static str { $desc } )?

            $(
                fn applies_to(&self, path: &str, method: &::http::Method) -> bool {
                    let _ = method;
                    if path != $scope_path {
                        return false;
                    }
                    $(
                        let allowed: &[::http::Method] = &[ $( ::http::Method::$scope_method ),+ ];
                        if !allowed.contains(method) {
                            return false;
                        }
                    )?
                    true
                }
            )?

            fn migrate_request(
                &self,
                req: &mut $crate::core::RequestMigration<'_>,
            ) -> ::core::result::Result<(), $crate::core::MigrationError> {
                $( $crate::core::ops::rename_field(req.body, $rf_from, $rf_to)?; )*
                $( $crate::core::ops::add_field_if_missing(req.body, $fd_name, $fd_default)?; )*
                $( $crate::core::ops::drop_field(req.body, $fe_name)?; )*
                ::core::result::Result::Ok(())
            }

            fn migrate_response(
                &self,
                resp: &mut $crate::core::ResponseMigration<'_>,
            ) -> ::core::result::Result<(), $crate::core::MigrationError> {
                $( $crate::core::ops::rename_field(resp.body, $rf_to, $rf_from)?; )*
                $( $crate::core::ops::drop_field(resp.body, $fd_name)?; )*
                $( $crate::core::ops::add_field_if_missing(resp.body, $fe_name, $fe_default)?; )*
                ::core::result::Result::Ok(())
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::{change, RequestMigration, ResponseMigration, VersionChange};
    use http::{HeaderMap, Method};
    use serde_json::{json, Value};
    use std::collections::HashMap;

    version_change! {
        pub struct Rename;
        id: "Rename";
        rename_field: "old" => "new";
    }

    version_change! {
        pub struct AddedField;
        id: "AddedField";
        field_didnt_exist: "tax_id" => Value::Null;
    }

    fn make_req<'a>(
        body: &'a mut Value,
        headers: &'a mut HeaderMap,
        query: &'a mut HashMap<String, String>,
        method: &'a Method,
    ) -> RequestMigration<'a> {
        RequestMigration { body, headers, query, path: "/x", method }
    }
    fn make_resp<'a>(
        body: &'a mut Value,
        status: &'a mut http::StatusCode,
        headers: &'a mut HeaderMap,
    ) -> ResponseMigration<'a> {
        ResponseMigration { body, status, headers }
    }

    #[test]
    fn rename_macro_forward_and_backward() {
        let c = Rename;
        let mut body = json!({"old": 1});
        let mut h = HeaderMap::new();
        let mut q = HashMap::new();
        let m = Method::POST;
        c.migrate_request(&mut make_req(&mut body, &mut h, &mut q, &m)).unwrap();
        assert_eq!(body, json!({"new": 1}));

        let mut body = json!({"new": 1});
        let mut h = HeaderMap::new();
        let mut s = http::StatusCode::OK;
        c.migrate_response(&mut make_resp(&mut body, &mut s, &mut h)).unwrap();
        assert_eq!(body, json!({"old": 1}));
    }

    #[test]
    fn added_field_macro_injects_then_strips() {
        let c = AddedField;
        let mut body = json!({});
        let mut h = HeaderMap::new();
        let mut q = HashMap::new();
        let m = Method::POST;
        c.migrate_request(&mut make_req(&mut body, &mut h, &mut q, &m)).unwrap();
        assert_eq!(body, json!({"tax_id": null}));

        let mut body = json!({"tax_id": "T1", "name": "Acme"});
        let mut h = HeaderMap::new();
        let mut s = http::StatusCode::OK;
        c.migrate_response(&mut make_resp(&mut body, &mut s, &mut h)).unwrap();
        assert_eq!(body, json!({"name": "Acme"}));
    }

    #[test]
    fn macro_id_and_change_helper() {
        let c = change(Rename);
        assert_eq!(c.id(), "Rename");
    }

    version_change! {
        pub struct ScopedToInvoices;
        id: "ScopedToInvoices";
        scope: path = "/invoices", methods = [POST, PUT];
        rename_field: "old" => "new";
    }

    #[test]
    fn scope_path_method_filter() {
        let c = ScopedToInvoices;
        assert!(c.applies_to("/invoices", &Method::POST));
        assert!(c.applies_to("/invoices", &Method::PUT));
        assert!(!c.applies_to("/invoices", &Method::GET));
        assert!(!c.applies_to("/users", &Method::POST));
    }

    version_change! {
        pub struct ScopedAnyMethod;
        id: "ScopedAnyMethod";
        scope: path = "/things";
        rename_field: "a" => "b";
    }

    #[test]
    fn scope_path_only_allows_any_method() {
        let c = ScopedAnyMethod;
        assert!(c.applies_to("/things", &Method::GET));
        assert!(c.applies_to("/things", &Method::DELETE));
        assert!(!c.applies_to("/other", &Method::GET));
    }
}
