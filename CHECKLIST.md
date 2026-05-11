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
- [x] `#[derive(CadraResourceKind)]` on enums
- [x] Per-variant `#[cadra(prefix = "...", object = "...")]`
- [x] Generate `impl ResourceKind` (`prefix`, `object`)
- [x] Generate `from_prefix(prefix: &str) -> Option<Self>`
- [x] Generate `ALL_RESOURCE_KINDS: &[Self]`
- [x] Compile-time prefix-uniqueness check (best-effort via const)
- [ ] trybuild compile-fail: duplicate prefix
- [ ] trybuild compile-fail: missing attribute
- [ ] insta snapshot of generated code

### 3b. CadraResource
- [x] `#[derive(CadraResource)]` on structs
- [x] Struct-level `#[cadra(object = "...", prefix = "...")]`
- [x] Field attributes: `id`, `filterable`, `sortable`, `expandable`, `includable`, `rename = "..."`, `relation = "..."` (column deferred to seaorm phase)
- [x] Generate static `ResourceMetadata`
- [x] Generate `impl ApiResource` (`OBJECT`, `PREFIX`, `metadata()`)
- [x] Reject struct without `#[cadra(id)]` field
- [ ] trybuild compile-fail tests for invalid attribute combinations
- [ ] insta snapshot tests

### 3c. Macros crate plumbing
- [x] Update `cadra-macros/Cargo.toml` (`syn`, `quote`, `proc-macro2`)
- [x] Replace stub `derive_cadra_resource` / `derive_cadra_resource_kind`
- [ ] Reexport from `cadra` facade behind `macros` feature

## Phase 4 — cadra-axum

- [x] `extract/query.rs`: `CadraQuery<R>` extractor (`FromRequestParts`)
- [x] `extract/path_id.rs`: `PublicIdPath<K>` extractor
- [x] `extract/query_id.rs`: `PublicIdQuery<K>` extractor
- [x] `response/error.rs`: `ApiError` + `IntoResponse`
- [x] `response/json.rs`: `CadraJson<T>` envelope wrapper + `IntoResponse`
- [x] `prelude.rs`: convenience re-exports
- [ ] Integration tests with `tower::ServiceExt::oneshot`:
  - [x] Valid query → 200 + envelope
  - [x] Invalid filter field → 400 + error envelope
  - [x] Unsupported operator → 400
  - [x] Limit too large → 400
  - [x] Path public ID wrong kind → 404

## Phase 5 — cadra-seaorm

### 5a. Column mapping
- [x] `CadraEntity` trait: column-name → SeaORM column mapping
- [x] Helper macro / blanket impl pattern documented in entity.rs doctest

### 5b. Filter translation
- [x] `FilterExpr` → `sea_query::SimpleExpr`
- [x] Per-op: Eq, Ne, Gt, Gte, Lt, Lte (numeric/date/uuid)
- [x] `In` → `Expr::col().is_in([...])`
- [x] `Contains` → `Expr::col().like("%v%")` with safe escaping
- [x] Type coercion via scalar_to_value
- [x] Public-ID handling: decoded at extractor; SeaORM sees Uuid

### 5c. Sort translation
- [x] `SortExpr` → `select.order_by(col, Order)`

### 5d. Cursor pagination
- [x] `decode_cursor_into_filter`: single-key + id tie-breaker (multi-key deferred)
- [x] `LIMIT n+1` to detect `has_more`
- [ ] Build `next_cursor` from last row (deferred — needs row-key extraction)
- [ ] Stable when sort has multiple keys (deferred)

### 5e. End-to-end apply
- [x] `apply_query(select, valid_ast) -> Select<E>`
- [x] `list_paginated(select, valid, db) -> CursorPage<E::Model>`
- [x] Integration test against in-memory SQLite (6 tests)

## Phase 6 — cadra-openapi (UNIFIED — only OpenAPI in workspace)

### 6a. Backend abstraction
- [x] `OpenApiBackend` trait (MVP only utoipa via JSON Value)
- [x] JSON Value emission consumed by utoipa or any spec consumer

### 6b. Parameters
- [x] `parameter_specs(meta)` emits:
  - [x] `limit` (integer, default 20, max 100)
  - [x] `starting_after`, `ending_before` (strings)
  - [x] `sort` (string, comma-separated)
  - [x] `expand[]`, `include[]` (string arrays)
  - [x] `fields[<resource>]` (string)
  - [x] One Parameter per filterable field × supported op

### 6c. Schemas
- [x] Public-ID format schema (regex)
- [x] Single envelope schema
- [x] List envelope schema
- [x] Error envelope schema
- [x] Enum field values exposed as `enum: [...]`

### 6d. Axum route
- [x] `routes::<S>()` mounting `/openapi.json`
- [ ] Snapshot tests for generated spec

### 6e. Per-version support (gated)
- [x] `versioning` feature flag wires cadra-cadwyn
- [x] When enabled: accepts cadra-cadwyn::VersionBundle, walks backward chain, emits per-version spec via openapi_delta
- [ ] `/openapi.json?v=YYYY-MM-DD` route (deferred — Phase 7d follow-up)

## Phase 7 — cadra-cadwyn absorption (kill standalone cadwyn-*)

### 7a. Port versioning core (cadwyn-core → cadra-cadwyn/src/core/)
- [x] mkdir `cadra-cadwyn/src/core/`
- [x] Copy version/change/bundle/dispatch/migration/ops/side_effect/error/macros.rs
- [x] Add `core/mod.rs` re-exporting public items
- [x] Rewrite imports: `use crate::xxx` → `use super::xxx` in integration (peer modules)
- [x] Update `version_change!` macro `$crate::xxx` → `$crate::core::xxx`
- [x] cadra-cadwyn Cargo.toml: drop cadwyn-core, add direct deps
- [x] cadra-cadwyn lib.rs: `pub mod core;` + re-exports
- [x] All ported tests pass (37 unit + 2 doctest)

### 7b. Port axum integration (cadwyn-axum → cadra-cadwyn/src/integration/)
- [x] mkdir `cadra-cadwyn/src/integration/`
- [x] Copy body/config/error/extractor/layer/router/service/prelude.rs
- [x] Add integration/mod.rs mirroring cadwyn-axum lib.rs
- [x] Rewrite imports: `use cadwyn_core::xxx` → `use crate::core::xxx`
- [x] Rewrite imports: `use crate::xxx` → `use super::xxx` in integration
- [x] cadra-cadwyn Cargo.toml: drop cadwyn-axum, add axum/tower/http stack
- [x] cadra-cadwyn lib.rs: `pub mod integration;` + prelude
- [x] Integration tests carried over (path_dispatch + query_dispatch + end_to_end)

### 7c. Bridge over Cadra primitives
- [x] `CadraVersionedQuery<R>` extractor — combines cadra-core parsing + cadwyn VersionContext
- [ ] `migrate_envelope` helper for response migration on ApiEnvelope (deferred to future PR)
- [ ] Unit tests on the bridge

### 7d. Move per-version OpenAPI logic into cadra-openapi
- [x] cadra-openapi `versioning` feature: depends on cadra-cadwyn
- [x] Port OpenApiPerVersion::build into cadra-openapi::versioning
- [ ] Port `/openapi.json?v=...` route variant (deferred — current /openapi.json route serves HEAD spec)
- [x] cadwyn-openapi-utoipa deleted; logic absorbed into cadra-openapi

### 7e. Delete vendored cadwyn-* crates
- [x] Remove `crates/cadwyn`
- [x] Remove `crates/cadwyn-core`
- [x] Remove `crates/cadwyn-axum`
- [x] Remove `crates/cadwyn-macros`
- [ ] Remove `crates/cadwyn-openapi-utoipa` (already removed; per-version openapi logic to merge into cadra-openapi in Phase 7d)
- [x] Remove `crates/cadwyn-test-utils`
- [x] Update workspace members + workspace.dependencies (cadwyn-* removed)

### 7f. Facade rename
- [x] cadra::cadwyn module renamed → cadra::versioning
- [x] Facade feature flag renamed: cadwyn → versioning
- [x] Updated prelude re-exports

### 7g. Verify
- [x] `cargo test --workspace --all-features` green (146 passed)
- [x] `cargo clippy -D warnings` green
- [x] `cargo doc --no-deps` no warnings
- [x] No reference to standalone cadwyn crate remains

## Phase 8 — example app (end-to-end MVP demo)

### 8a. Domain
- [x] entity/user.rs SeaORM entity (id Uuid, email, status, created_at, organization_id)
- [x] entity/organization.rs SeaORM entity
- [x] migration/m_20260101_init.rs creates both tables

### 8b. Resources
- [x] kind.rs: AppResourceKind via CadraResourceKind, plus UserKind / OrgKind unit structs
- [x] resource/user.rs UserResource via CadraResource + CadraEntity impl
- [x] resource/organization.rs same

### 8c. Plumbing
- [x] state.rs: AppState { db: DatabaseConnection }
- [x] db.rs: connect + migrate (sea-orm-migration)
- [x] error.rs: AppError + IntoResponse via cadra::axum::ApiError

### 8d. Handlers
- [x] api/users.rs::list — CadraQuery<UserResource> + SeaORM
- [x] api/users.rs::get_one — PublicIdPath<UserKind>
- [x] api/organizations.rs list + get_one
- [x] Health + readiness endpoints

### 8e. OpenAPI
- [x] Generate spec via cadra-openapi at startup
- [x] Mount at /openapi.json

### 8f. Optional versioning demo
- [ ] Optional versioning demo (deferred to follow-up PR)
- [ ] CadraVersionedQuery<UserResource> in users handler (deferred)
- [ ] OpenAPI per-version test (deferred)

### 8g. End-to-end tests
- [x] email[eq]=a.com returns user
- [x] status[in]=active,pending filters multi-value
- [x] sort=-created_at&limit=2 paginates
- [ ] starting_after=<cursor> next page (deferred — needs next_cursor builder)
- [ ] expand[]=organization swaps ID for embedded object (deferred)
- [ ] fields[users]=id,email sparse fieldset (deferred)
- [x] /users/<wrong-kind-id> returns 404 with stable error shape

## Phase 9 — release

- [ ] Criterion benches (deferred — performance characteristics good enough for v0.1)
- [ ] mdBook docs: quickstart filled in; concepts/recipes/comparison deferred
- [x] cargo package --allow-dirty cadra-id verified clean (xtask release handles bottom-up publishing)
- [ ] Tag v0.1.0 (deferred — needs publish first)
- [ ] GitHub release notes (deferred)

---

## Test ledger (running total)

| Crate | Tests | Status |
|---|---:|---|
| cadra-id                  | 29 | ✅ |
| cadra-core                | 54 | ✅ |
| cadra-macros              | 10 | ✅ |
| cadra-axum                |  8 | ✅ |
| cadra-seaorm              |  6 | ✅ |
| cadra-openapi             |  2 | ✅ |
| cadra-cadwyn (absorbed)   | 39 | ✅ |
| example-axum-seaorm-basic |  7 | ✅ |
| **Total**                 | **155** | |
