#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub use cadwyn_core::*;

// Declarative `version_change!` lives in cadwyn-core and is re-exported here.
// Proc-macro variants in cadwyn-macros are placeholders for richer future syntax.
#[cfg(feature = "macros")]
#[cfg_attr(docsrs, doc(cfg(feature = "macros")))]
pub use cadwyn_macros::{endpoint, schema};

#[cfg(feature = "axum")]
#[cfg_attr(docsrs, doc(cfg(feature = "axum")))]
pub mod axum {
    pub use cadwyn_axum::*;
}

#[cfg(feature = "openapi-utoipa")]
#[cfg_attr(docsrs, doc(cfg(feature = "openapi-utoipa")))]
pub mod openapi {
    pub use cadwyn_openapi_utoipa::*;
}

pub mod prelude {
    pub use cadwyn_core::{
        change, version_change, CadwynError, HeaderResolver, MigrationError, RequestMigration,
        ResponseMigration, Version, VersionBundle, VersionChange, VersionId, VersionResolver,
    };

    #[cfg(feature = "axum")]
    pub use cadwyn_axum::prelude::*;
}
