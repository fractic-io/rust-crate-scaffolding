# fractic-crate-scaffolding

Procedural macros that derive a repository's boilerplate from one
definition: `repository_scaffolding!` (named operations with typed input /
output, execution style and `class`) and `crud_scaffolding!` (a DynamoDB
object graph). Each expands to the repository trait, input / output structs,
API Gateway handler macros, CRUD annotations and a machine-readable contract
module that an agent CLI can dispatch over.

A workspace of three crates: the façade at the root, which is the only one
consumers depend on, `macros/` (`fractic-crate-scaffolding-macros`) and
`contract/` (`fractic-repository-contract`).

- `src/hdr/mod.rs` is the public interface: it lists every name a client can
  import, and `lib.rs` re-exports it at the crate root. Code can move behind
  it freely; a name added, renamed or removed there changes the interface.
- `README.md` is also the crate's rustdoc front page, and its examples run
  as doctests. It is the README of all three crates: the `Cargo.toml` of
  `macros/` and `contract/` point at it, and only the façade includes it as
  its crate docs.
- Test with `--workspace`; verify codegen changes by building the consumers.
- A feature exposed by both pipelines (handlers, contract dispatch,
  annotations) needs changes in both `macros/src/repository` and
  `macros/src/crud`, and a case in the integration test.
- Generated code must resolve in the consuming crate. It reaches this
  workspace only as `::fractic_crate_scaffolding`, so what it calls is listed
  in `src/hdr/mod.rs`, and every other crate it names is in the README's
  table of dependencies; a new one is added there and to the façade's
  `[dev-dependencies]`, which the README's examples compile against.

## Docs

- `_/overview.md`: the non-obvious parts (façade crate, two pipelines,
  contract module, operation classes). Keep it current when the pipelines
  change.
