#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub use cadra_core::*;
pub use cadra_id as id;

#[cfg(feature = "macros")]
#[cfg_attr(docsrs, doc(cfg(feature = "macros")))]
pub use cadra_macros::*;

#[cfg(feature = "axum")]
#[cfg_attr(docsrs, doc(cfg(feature = "axum")))]
pub mod axum {
    pub use cadra_axum::*;
}

#[cfg(feature = "openapi")]
#[cfg_attr(docsrs, doc(cfg(feature = "openapi")))]
pub mod openapi {
    #[allow(unused_imports)]
    pub use cadra_openapi::*;
}

#[cfg(feature = "seaorm")]
#[cfg_attr(docsrs, doc(cfg(feature = "seaorm")))]
pub mod seaorm {
    #[allow(unused_imports)]
    pub use cadra_seaorm::*;
}

#[cfg(feature = "cadwyn")]
#[cfg_attr(docsrs, doc(cfg(feature = "cadwyn")))]
pub mod cadwyn {
    #[allow(unused_imports)]
    pub use cadra_cadwyn::*;
}

pub mod prelude {
    pub use cadra_core::{
        ApiEnvelope, ApiPageEnvelope, ApiResource, CursorPageRequest, FilterExpr, FilterOp, QueryAst,
        ResourceField, ResourceMetadata, ScalarValue, SortDir, SortExpr, ValidQueryAst,
    };
    pub use cadra_id::{decode_expected, encode, PublicId, PublicIdError, ResourceKind};
}
