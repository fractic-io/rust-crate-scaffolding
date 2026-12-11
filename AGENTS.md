# fractic-crate-scaffolding

Procedural macros that derive a repository's boilerplate from one
definition: `repository_scaffolding!` (named operations with typed input /
output, execution style and `class`) and `crud_scaffolding!` (a DynamoDB
object graph). Each expands to the repository trait, input / output structs,
API Gateway handler macros, CRUD annotations and a machine-readable contract
module that an agent CLI can dispatch over.

A workspace of three crates: the façade at the root, which is the only one
consumers depend on, `macros/` (`fractic-crate-scaffolding-macros`) and
`contract/` (`fractic-repository-contract`, the descriptors and codecs the
generated contract modules call).

- `src/hdr/mod.rs` is the public interface: it names every export, and
  clients import them from the crate root. `README.md` is also the façade's
  rustdoc front page, so `cargo test` compiles its examples, and the
  `Cargo.toml` of `macros/` and `contract/` name it as their README too.
- Test with `--workspace`; verify codegen changes by building the consumers.
- The two macros are separate pipelines, `macros/src/repository` and
  `macros/src/crud`, each `ast.rs` (parse) → `model.rs` (validate and
  normalise) → `codegen/*.rs` (emit). A feature both expose (handlers,
  contract dispatch, annotations) needs changes in both, and a case in the
  integration test.
- Generated code must resolve in the consuming crate. It reaches this
  workspace only as `::fractic_crate_scaffolding`, so what it calls is listed
  in `src/hdr/mod.rs`, and every other crate it names is in the README's
  table of dependencies; a new one is added there and to the façade's
  `[dev-dependencies]`, which the README's examples compile against.
