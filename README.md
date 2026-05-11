# cadra

Stripe-style API framework for Rust on top of [Axum](https://github.com/tokio-rs/axum)
and [SeaORM](https://github.com/SeaQL/sea-orm).

Provides:

- Typed filters, sorting, opaque cursor pagination
- Stripe-style public IDs (`usr_01H...`)
- Stable single-object and list response envelopes
- `include` / `expand` for related resources
- OpenAPI generated from the same metadata used at runtime
- Optional API versioning via [`cadwyn`](https://github.com/Qwizi/cadwyn-rs)

## Status

Pre-release. v0.1.0 in development.

## Workspace

| Crate | What |
|---|---|
| `cadra` | Facade crate; re-exports + prelude. |
| `cadra-id` | Public ID encoding (base62 UUID) + `ResourceKind`. |
| `cadra-core` | Query AST, parser, validator, metadata, envelopes, cursor codec. |
| `cadra-macros` | `#[derive(CadraResource)]`, `#[derive(CadraResourceKind)]`. |
| `cadra-seaorm` | SeaORM backend: `QueryAst → Select<E>`. |
| `cadra-axum` | Axum extractors, error responses, JSON envelopes. |
| `cadra-openapi` | OpenAPI generation. |
| `cadra-cadwyn` | Optional bridge to `cadwyn` for API versioning. |

## License

Dual-licensed under MIT or Apache-2.0 at your option.
