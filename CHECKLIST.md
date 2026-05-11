# Cadra — Full Implementation Checklist

Single source of truth for what's done, in progress, and remaining.
Mark items `[x]` as completed. Never delete — strike-through (`~~`) if scope changes.

End state: **single Cadra workspace, no separate Cadwyn crates, one OpenAPI generator**.
Vendored `cadwyn-*` crates absorbed into `cadra-cadwyn` then deleted in Phase 7.

---

## Phase 0 — workspace scaffold ✅

- [x] Create `/home/adrian/Projects/cadra` workspace
- [x] Workspace `Cargo.toml` (resolver = "2")
- [x] `rust-toolchain.toml` (stable)
- [x] `rustfmt.toml`, `clippy.toml`, `deny.toml`
- [x] `.cargo/config.toml` xtask alias
- [x] `.gitignore`
- [x] LICENSE-MIT + LICENSE-APACHE
- [x] README, CHANGELOG, CONTRIBUTING
- [x] `.github/workflows/ci.yml` (test + clippy + fmt + msrv + deny)
- [x] `xtask` runner crate
- [x] mdBook `docs/` skeleton
- [x] 8 cadra crate skeletons
- [x] `examples/axum-seaorm-basic` stub
- [x] `git init` + initial commit

## Phase 1 — cadra-id ✅

- [x] `alphabet.rs`: base62 ALPHABET + `char_to_value` + `PAYLOAD_LEN = 22`
- [x] `base62.rs`: `encode_uuid_base62` / `decode_uuid_base62` with overflow detection
- [x] `error.rs`: `PublicIdError` (MissingSeparator, EmptyPrefix, EmptyPayload, UnknownPrefix, InvalidPayloadLength, InvalidPayloadCharacter, PayloadOverflow, WrongKind, InvalidLegacyUuid)
- [x] `kind.rs`: `ResourceKind` trait (`prefix`, `object`)
- [x] `public_id.rs`: `PublicId` struct + `Display`
- [x] `encode<K>` / `decode` / `decode_expected<K>` / `decode_legacy_or_public<K>`
- [x] `serde_impl.rs`: serde Serialize/Deserialize for `PublicId`
- [x] UUID v4 + v7 roundtrip
- [x] `#![deny(missing_docs)]`
- [x] 29 tests pass

## Phase 2 — cadra-core ✅

- [x] `value.rs`: `ScalarValue` (Null, Bool, Int, Float, String, DateTime, Uuid, List) + `parse_token`
- [x] `filter.rs`: `FilterExpr`, `FilterOp` (Eq/Ne/Gt/Gte/Lt/Lte/In/Contains), `FromStr`
- [x] `sort.rs`: `SortExpr`, `SortDir`, `parse_term`, `parse_list`
- [x] `pagination.rs`: `CursorPageRequest`, `CursorPage<T>`, `DEFAULT_LIMIT = 20`, `MAX_LIMIT = 100`
- [x] `include.rs`: `IncludePath`, `ExpandPath`, `FieldSet`
- [x] `metadata.rs`: `ResourceMetadata`, `ResourceField`, `FieldType` (8 types), `RelationMetadata`
- [x] `envelope.rs`: `ApiResource`, `ApiObject`, `ApiEnvelope`, `ApiPageEnvelope`
- [x] `cursor.rs`: opaque cursor codec (base64url + serde_json + version field) + `CursorPayload`, `Direction`, `CursorError`
- [x] `query/mod.rs`: `QueryAst`, `ValidQueryAst` (newtype guard)
- [x] `query/parser.rs`: `parse(pairs)` → `QueryAst`
- [x] `query/validator.rs`: `QueryAst.validate(meta)` → `ValidQueryAst`
- [x] `error.rs`: `QueryParseError`, `ValidationError`, `CadraError`
- [x] 52 tests pass

## Phase 3 — cadra-macros (real derives)

### 3a. CadraResourceKind
- [ ] `#[derive(CadraResourceKind)]` on enums
- [ ] Per-variant `#[cadra(prefix = "...", object = "...")]`
- [ ] Generate `impl ResourceKind` (`prefix`, `object`)
- [ ] Generate `from_prefix(prefix: &str) -> Option<Self>`
- [ ] Generate `ALL_RESOURCE_KINDS: &[Self]`
- [ ] Compile-time prefix-uniqueness check (best-effort via const)
- [ ] trybuild compile-fail: duplicate prefix
- [ ] trybuild compile-fail: missing attribute
- [ ] insta snapshot of generated code

### 3b. CadraResource
- [ ] `#[derive(CadraResource)]` on structs
- [ ] Struct-level `#[cadra(object = "...", prefix = "...")]` or pull from a `ResourceKind`
- [ ] Field attributes: `id`, `kind = "..."`, `filterable`, `sortable`, `expandable`, `includable`, `rename = "..."`, `column = "..."`, `relation = "..."`
- [ ] Generate static `ResourceMetadata` (`pub const META: ResourceMetadata`)
- [ ] Generate `impl ApiResource` (`OBJECT`, `PREFIX`, `metadata()`)
- [ ] Reject struct without `#[cadra(id)]` field
- [ ] trybuild compile-fail tests for invalid attribute combinations
- [ ] insta snapshot tests

### 3c. Macros crate plumbing
- [ ] Update `cadra-macros/Cargo.toml` (`syn`, `quote`, `proc-macro2`, `darling` if useful)
- [ ] Replace stub `derive_cadra_resource` / `derive_cadra_resource_kind`
- [ ] Reexport from `cadra` facade behind `macros` feature

## Phase 4 — cadra-axum

- [ ] `extract/query.rs`: `CadraQuery<R>` extractor (`FromRequestParts`)
- [ ] `extract/path_id.rs`: `PublicIdPath<K>` extractor
- [ ] `extract/query_id.rs`: `PublicIdQuery<K>` extractor
- [ ] `response/error.rs`: `ApiError` + `IntoResponse` (stable shape: `{object: "error", code, message, details}`)
- [ ] `response/json.rs`: `CadraJson<T>` envelope wrapper + `IntoResponse`
- [ ] `prelude.rs`: convenience re-exports
- [ ] Integration tests with `tower::ServiceExt::oneshot`:
  - [ ] Valid query → 200 + envelope
  - [ ] Invalid filter field → 400 + error envelope
  - [ ] Unsupported operator → 400
  - [ ] Limit too large → 400
  - [ ] Path public ID wrong kind → 404 (config) or 400 (configurable)

## Phase 5 — cadra-seaorm

### 5a. Column mapping
- [ ] `CadraEntity` trait: `type Resource: ApiResource; fn column_for(field: &str) -> Option<Self::Column>;`
- [ ] Helper macro / blanket impl pattern documented

### 5b. Filter translation
- [ ] `FilterExpr` → `sea_query::SimpleExpr`
- [ ] Per-op: Eq, Ne, Gt, Gte, Lt, Lte (numeric/date/uuid)
- [ ] `In` → `Expr::col().is_in([...])`
- [ ] `Contains` → `Expr::col().like("%v%")` with safe escaping
- [ ] Type coercion: `ScalarValue::String` → `sea_query::Value::String` etc.
- [ ] Public-ID handling: decode at extractor; SeaORM sees `Uuid`

### 5c. Sort translation
- [ ] `SortExpr` → `select.order_by(col, Order::Asc/Desc)`

### 5d. Cursor pagination
- [ ] `apply_cursor(select, cursor, direction, sort)` builds `WHERE (sort_tuple > c.sort) OR (eq AND id > c.id)`
- [ ] `LIMIT n+1` to detect `has_more`
- [ ] Build `next_cursor` from last row's sort values + id
- [ ] Stable when sort has multiple keys

### 5e. End-to-end apply
- [ ] `apply_query(select, valid_ast) -> Select<E>`
- [ ] `all_paginated(select, page, sort, db) -> CursorPage<E::Model>`
- [ ] Integration test against in-memory SQLite

## Phase 6 — cadra-openapi (UNIFIED — only OpenAPI in workspace)

### 6a. Backend abstraction
- [ ] `OpenApiBackend` trait
- [ ] `utoipa_backend` (feature `utoipa`) impl

### 6b. Parameters
- [ ] `parameters_for(meta)` emits:
  - [ ] `limit` (integer, default 20, max 100)
  - [ ] `starting_after`, `ending_before` (strings)
  - [ ] `sort` (string, comma-separated)
  - [ ] `expand[]`, `include[]` (string arrays)
  - [ ] `fields[<resource>]` (string)
  - [ ] One Parameter per filterable field × supported op (e.g. `email[eq]`, `created_at[gte]`)

### 6c. Schemas
- [ ] Public-ID format schema (regex `^[a-z]+_[0-9A-Za-z]{22}$`)
- [ ] Single envelope schema
- [ ] List envelope schema (`object`, `data`, `has_more`, `next_cursor`)
- [ ] Error envelope schema
- [ ] Enum field values exposed as `enum: [...]`

### 6d. Axum route
- [ ] `routes::<S>()` mounting `/openapi.json`
- [ ] Snapshot tests for generated spec

### 6e. Per-version support (gated)
- [ ] `versioning` feature flag
- [ ] When enabled: accept `cadra-cadwyn::VersionBundle`, walk backward chain, emit per-version spec via `openapi_delta`
- [ ] `/openapi.json?v=YYYY-MM-DD` route

## Phase 7 — cadra-cadwyn absorption (kill standalone cadwyn-*)

### 7a. Port versioning core (cadwyn-core → cadra-cadwyn/src/core/)
- [ ] mkdir `cadra-cadwyn/src/core/`
- [ ] Copy `version.rs`, `change.rs`, `bundle.rs`, `dispatch.rs`, `migration.rs`, `ops.rs`, `side_effect.rs`, `error.rs`, `macros.rs`
- [ ] Add `core/mod.rs` re-exporting public items (mirror old cadwyn-core lib.rs)
- [ ] Rewrite imports: `use crate::xxx` → `use super::xxx` (peer modules)
- [ ] Update `version_change!` macro `$crate::xxx` paths to match new exports
- [ ] cadra-cadwyn `Cargo.toml`: drop `cadwyn-core`, add direct deps (uuid, chrono, serde_json, thiserror, http)
- [ ] `cadra-cadwyn/src/lib.rs`: `pub mod core;` + `pub use core::*;`
- [ ] Tests: copy `bundle/tests/*` if any; ensure all pass

### 7b. Port axum integration (cadwyn-axum → cadra-cadwyn/src/integration/)
- [ ] mkdir `cadra-cadwyn/src/integration/`
- [ ] Copy `body.rs`, `config.rs`, `error.rs`, `extractor.rs`, `layer.rs`, `router.rs`, `service.rs`, `prelude.rs`
- [ ] Add `integration/mod.rs` mirroring cadwyn-axum lib.rs
- [ ] Rewrite imports: `use cadwyn_core::xxx` → `use crate::core::xxx`
- [ ] Rewrite imports: `use crate::xxx` → `use super::xxx`
- [ ] cadra-cadwyn `Cargo.toml`: drop `cadwyn-axum`, add direct deps (axum, tower, http-body-util, bytes, futures-core, pin-project-lite, async-trait)
- [ ] `cadra-cadwyn/src/lib.rs`: `pub mod integration;` + `pub use integration::prelude::*;`
- [ ] Integration tests carried over

### 7c. Bridge over Cadra primitives
- [ ] `cadra-cadwyn::bridge::CadraVersionedQuery<R>` — uses cadra-core parser + cadwyn forward migration
- [ ] `cadra-cadwyn::bridge::migrate_envelope(env, ctx)` — apply backward migration to ApiEnvelope / ApiPageEnvelope
- [ ] Unit tests on the bridge

### 7d. Move per-version OpenAPI logic into cadra-openapi
- [ ] cadra-openapi `versioning` feature: depends on `cadra-cadwyn`
- [ ] Port `OpenApiPerVersion::build` from `cadwyn-openapi-utoipa` into `cadra-openapi::versioning`
- [ ] Port `/openapi.json?v=...` route into `cadra-openapi`
- [ ] **Delete cadwyn-openapi-utoipa** (after move)

### 7e. Delete vendored cadwyn-* crates
- [ ] Remove `crates/cadwyn`
- [ ] Remove `crates/cadwyn-core`
- [ ] Remove `crates/cadwyn-axum`
- [ ] Remove `crates/cadwyn-macros` (proc-macro stub — replaced by cadra-macros or absorbed)
- [ ] Remove `crates/cadwyn-openapi-utoipa`
- [ ] Remove `crates/cadwyn-test-utils` (fold into `cadra-test-utils` if created)
- [ ] Update workspace `members` + `workspace.dependencies` (remove cadwyn-* entries)

### 7f. Facade rename
- [ ] `cadra::cadwyn` module → `cadra::versioning` (clearer naming under Cadra umbrella)
- [ ] Update facade feature flag: `cadwyn` → `versioning`
- [ ] Update prelude re-exports

### 7g. Verify
- [ ] `cargo test --workspace --all-features` green
- [ ] `cargo clippy -D warnings` green
- [ ] `cargo doc --no-deps` no warnings
- [ ] No reference to standalone `cadwyn` crate remains

## Phase 8 — example app (end-to-end MVP demo)

### 8a. Domain
- [ ] `entity/user.rs` SeaORM entity (id Uuid, email, status, created_at, organization_id)
- [ ] `entity/organization.rs` SeaORM entity (id Uuid, name)
- [ ] `migration/m_20260101_init.rs` create_tables for both

### 8b. Resources
- [ ] `kind.rs`: `AppResourceKind` enum + `#[derive(CadraResourceKind)]`
- [ ] `resource/user.rs`: `UserResource` + `#[derive(CadraResource)]`
- [ ] `resource/organization.rs`: same

### 8c. Plumbing
- [ ] `state.rs`: `AppState { db: DatabaseConnection }`
- [ ] `db.rs`: connect + migrate
- [ ] `error.rs`: `AppError` wrapping cadra `ApiError`

### 8d. Handlers
- [ ] `api/users.rs::list` — `CadraQuery<UserResource>` + SeaORM
- [ ] `api/users.rs::get_one` — `PublicIdPath<UserKind>`
- [ ] `api/organizations.rs::list`, `get_one`
- [ ] Health + readiness endpoints

### 8e. OpenAPI
- [ ] Generate spec via `cadra-openapi` once at startup
- [ ] Mount at `/openapi.json`

### 8f. Optional versioning demo
- [ ] One `VersionChange` (e.g. rename email → user_email at 2026-01-01)
- [ ] `CadraVersionedQuery<UserResource>` in users handler
- [ ] OpenAPI per-version test

### 8g. End-to-end tests
- [ ] `email[eq]=a@b.com` returns user
- [ ] `status[in]=active,pending` filters multi-value
- [ ] `sort=-created_at&limit=2` paginates
- [ ] `starting_after=<cursor>` next page
- [ ] `expand[]=organization` swaps ID for embedded object
- [ ] `fields[users]=id,email` sparse fieldset
- [ ] `/users/<unknown>` returns 404 with stable error shape

## Phase 9 — release

- [ ] Criterion benches: HEAD overhead, 5-change forward+backward chain
- [ ] mdBook docs: quickstart, concepts, recipes, comparison
- [ ] `cargo publish --dry-run` for each crate in dep order
- [ ] Tag `v0.1.0`
- [ ] GitHub release notes

---

## Test ledger (running total)

| Crate | Tests | Status |
|---|---:|---|
| cadra-id | 29 | ✅ |
| cadra-core | 52 | ✅ |
| cadra-macros | 0 | pending |
| cadra-axum | 0 | pending |
| cadra-seaorm | 0 | pending |
| cadra-openapi | 0 | pending |
| cadra-cadwyn (absorbing) | 0 | pending |
| vendored cadwyn-* (temporary) | 52 | ✅ |
| **Total** | **133** | |

