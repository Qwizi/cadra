# Cadra Implementation Checklist

Tracks every phase from scaffold through absorption of Cadwyn into Cadra.

End state: **single workspace, single OpenAPI generator, no separate Cadwyn crates**. `cadra-cadwyn` becomes the optional versioning module under the Cadra umbrella.

---

## Phase 0 — workspace scaffold

- [x] Create `/home/adrian/Projects/cadra` workspace
- [x] Workspace `Cargo.toml` with resolver = "2"
- [x] `rust-toolchain.toml` (stable)
- [x] `rustfmt.toml`, `clippy.toml`, `deny.toml`
- [x] `.cargo/config.toml` xtask alias
- [x] `.gitignore`
- [x] LICENSE-MIT + LICENSE-APACHE
- [x] README, CHANGELOG, CONTRIBUTING
- [x] `.github/workflows/ci.yml` (test + clippy + fmt + msrv + deny)
- [x] xtask runner crate
- [x] mdBook `docs/` skeleton
- [x] 8 cadra crate skeletons (cadra, cadra-id, cadra-core, cadra-macros, cadra-seaorm, cadra-axum, cadra-openapi, cadra-cadwyn)
- [x] examples/axum-seaorm-basic stub

## Phase 1 — cadra-id (foundation)

- [x] base62 alphabet + char_to_value
- [x] `encode_uuid_base62` / `decode_uuid_base62` with overflow detection
- [x] `PublicIdError` enum (9 variants)
- [x] `ResourceKind` trait
- [x] `PublicId` struct + `Display`
- [x] `encode<K>` / `decode` / `decode_expected<K>` / `decode_legacy_or_public<K>`
- [x] serde Serialize/Deserialize for `PublicId`
- [x] UUID v4 + v7 roundtrip tests
- [x] `#![deny(missing_docs)]`

## Phase 2 — cadra-core

- [x] `ScalarValue` (Null/Bool/Int/Float/String/DateTime/Uuid/List)
- [x] `FilterExpr`, `FilterOp` (8 ops), `FromStr`
- [x] `SortExpr`, `SortDir`, parser
- [x] `CursorPageRequest`, `CursorPage<T>`, DEFAULT_LIMIT, MAX_LIMIT
- [x] `IncludePath`, `ExpandPath`, `FieldSet`
- [x] `ResourceMetadata`, `ResourceField`, `FieldType` (8 types), `RelationMetadata`
- [x] `ApiResource`, `ApiObject`, `ApiEnvelope`, `ApiPageEnvelope`
- [x] Opaque cursor codec (base64url + serde_json + version field)
- [x] `QueryAst`, `ValidQueryAst` (newtype guard)
- [x] Query string parser (`Vec<(String, String)>` → `QueryAst`)
- [x] Validator (`QueryAst + ResourceMetadata` → `ValidQueryAst`)
- [x] `QueryParseError`, `ValidationError`, `CadraError`

## Phase 3 — cadra-macros (real derives)

- [ ] `#[derive(CadraResourceKind)]` — enum → `ResourceKind` impl + `from_prefix` + `ALL_RESOURCE_KINDS`
- [ ] `#[derive(CadraResource)]` — struct → `ResourceMetadata` static + `ApiResource` impl
- [ ] Field attributes: `id`, `kind`, `filterable`, `sortable`, `expandable`, `includable`, `rename`, `column`, `relation`
- [ ] Compile-time prefix-uniqueness check (best-effort)
- [ ] trybuild compile-fail tests
- [ ] insta snapshot tests of generated code

## Phase 4 — cadra-axum

- [ ] `CadraQuery<R>: FromRequestParts` (parses URL → ValidQueryAst)
- [ ] `PublicIdPath<K>: FromRequestParts` (decodes path segment → Uuid)
- [ ] `PublicIdQuery<K>: FromRequestParts` (decodes query param → Uuid)
- [ ] `ApiError` + `IntoResponse` (stable JSON error envelope)
- [ ] `CadraJson<T>: IntoResponse` (envelope wrapper)
- [ ] integration tests with `tower::ServiceExt::oneshot`

## Phase 5 — cadra-seaorm

- [ ] `CadraEntity` trait (column-name → SeaORM `Column` mapping)
- [ ] `FilterExpr` → `sea_query::Condition` (per op)
- [ ] `SortExpr` → SeaORM `order_by`
- [ ] Cursor pagination SQL builder (LIMIT n+1 + tuple WHERE)
- [ ] `apply_query(select, &valid_ast) -> Select<E>` end-to-end
- [ ] integration test against in-memory SQLite

## Phase 6 — cadra-openapi (UNIFIED — only OpenAPI gen in workspace)

- [ ] Backend trait + utoipa backend impl
- [ ] `parameters_for(&meta)` — emits limit / starting_after / ending_before / sort / expand[] / include[] / fields[] / per-field filter params
- [ ] `schemas_for(&meta)` — public ID format, single envelope, list envelope, error envelope
- [ ] axum `routes()` for `/openapi.json` (HEAD spec)
- [ ] Per-version variant gated behind `versioning` feature: `routes()` accepts optional version-bundle
- [ ] Snapshot tests for emitted spec

## Phase 7 — cadra-cadwyn (absorption — versioning becomes part of Cadra)

This phase ports the existing Cadwyn logic directly into `cadra-cadwyn`, so the standalone `cadwyn-*` crates can be deleted.

### 7a. Port versioning runtime
- [ ] Move `VersionId` trait + `Version` alias from `cadwyn-core` into `cadra-cadwyn::version`
- [ ] Move `VersionChange` trait into `cadra-cadwyn::change`
- [ ] Move `VersionBundle` + builder + chain precompute into `cadra-cadwyn::bundle`
- [ ] Move `RequestMigration` / `ResponseMigration` into `cadra-cadwyn::migration`
- [ ] Move `HeaderResolver` / `PathResolver` / `QueryResolver` + trait into `cadra-cadwyn::dispatch`
- [ ] Move `ops` helpers (rename_field / drop_field / add_field_if_missing) — or absorb into shared `cadra-core::ops`
- [ ] Move `version_change!` macro into `cadra-cadwyn::macros`
- [ ] Move `side_effect` machinery
- [ ] Move all errors

### 7b. Port axum integration
- [ ] Move `CadwynLayer` + `CadwynService` into `cadra-cadwyn::layer`
- [ ] Move `VersionContext` extractor into `cadra-cadwyn::extractor`
- [ ] Move `CadwynRouter` ergonomic builder into `cadra-cadwyn::router`
- [ ] Body buffer + stream-bypass helpers

### 7c. Bridge to Cadra primitives
- [ ] `CadraVersionedQuery<R>` extractor: cadwyn version migration applied to query AST before validation
- [ ] `migrate_envelope` helper for response-side migration on `ApiEnvelope` / `ApiPageEnvelope`
- [ ] `cadra-openapi` reads `cadra-cadwyn` bundle (when feature on) to emit per-version specs — **no separate openapi crate**

### 7d. Delete vendored cadwyn-* crates
- [ ] Remove `crates/cadwyn`
- [ ] Remove `crates/cadwyn-core`
- [ ] Remove `crates/cadwyn-macros`
- [ ] Remove `crates/cadwyn-axum`
- [ ] Remove `crates/cadwyn-openapi-utoipa` (logic now in `cadra-openapi`)
- [ ] Remove `crates/cadwyn-test-utils`
- [ ] Update workspace `members` + `workspace.dependencies`
- [ ] Update facade `cadra::cadwyn` re-exports → `cadra::versioning` (rename)

## Phase 8 — example app (end-to-end)

- [ ] Two SeaORM entities: `user`, `organization`
- [ ] `kind.rs` with `#[derive(CadraResourceKind)]`
- [ ] `resource/{user,organization}.rs` with `#[derive(CadraResource)]`
- [ ] Migration via sea-orm-migration crate
- [ ] Health + readiness endpoints
- [ ] List + get + expand handlers
- [ ] OpenAPI mounted at `/openapi.json`
- [ ] Optional: enable `versioning` feature, demonstrate one rename change
- [ ] Integration tests: filters, sort, cursor pagination, expand

## Phase 9 — release

- [ ] Criterion benches (HEAD overhead, full chain)
- [ ] mdBook docs filled in
- [ ] `cargo publish --dry-run` for every crate in dep order
- [ ] Tag v0.1.0
