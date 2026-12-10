# fractic-crate-scaffolding

Macros that generate what surrounds a repository from one definition of it.
`repository_scaffolding!` takes named operations with typed input and output,
and `crud_scaffolding!` takes a graph of `fractic-aws-dynamo` objects. Each
generates the repository trait, a macro that defines its API handlers and a
contract module, through which the repository is described and called by
operation name with JSON.

The crates `fractic-crate-scaffolding-macros` and
`fractic-repository-contract` are its parts and are not depended on directly.

## Use

```rust
use std::sync::Arc;

use fractic_server_error::ServerError;

mod notes {
    use fractic_crate_scaffolding::repository_scaffolding;

    repository_scaffolding!(
        NotesRepository;

        function add_note {
            class: write
            input: {
                title: String,
                #[serde(default)]
                pinned: bool,
            }
            output: {
                id: String,
            }
        }
        function count_notes {
            class: read
            input: None
            output: u32
        }
    );
}
use notes::{notes_repository_contract, NotesRepository};

struct NotesRepositoryImpl;

#[async_trait::async_trait]
impl NotesRepository for NotesRepositoryImpl {
    async fn add_note(&self, title: String, _pinned: bool) -> Result<String, ServerError> {
        Ok(format!("note-{title}"))
    }

    async fn count_notes(&self) -> Result<u32, ServerError> {
        Ok(1)
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), ServerError> {
    let output = notes_repository_contract::dispatch(
        Arc::new(NotesRepositoryImpl),
        "add-note",
        serde_json::json!({ "title": "milk" }),
    )
    .await?;
    assert_eq!(output, serde_json::json!({ "id": "note-milk" }));
    Ok(())
}
```

The invocation above generates:

- The trait `NotesRepository`, with one method per operation. The fields of
  an `input` are the method's arguments. An `output` with one field is
  returned as that field's type, and one with several fields as the struct
  `<Operation>Output`.
- The structs `AddNoteInput` and `AddNoteOutput`, the operation's input and
  output as they are serialised. Attributes on a field are kept.
- The macro `generate_notes_repository_handlers!`. Given an expression for
  an `Arc<dyn NotesRepository>`, it defines one function per operation, such
  as `add_note_handler(input: AddNoteInput) -> Result<AddNoteOutput,
  ServerError>`, which is what a `Function` route of `fractic-aws-apigateway`
  takes. The expression is evaluated inside each handler.
- The module `notes_repository_contract`. Its `DESCRIPTOR` lists every
  operation with its class and the fields of its input and output, and its
  `dispatch` calls an operation by its name in kebab case.

An operation starts with `function` (an `async` method), `blocking` (a
synchronous one), or `function_direct` or `blocking_direct`, whose method
returns the output itself instead of a `Result<_, ServerError>`. In its body:

| Key | Value |
| --- | --- |
| `input`, `output` | `None`, a type, or `{ field: Type, … }` |
| `class` | `read`, `write`, `destructive` or `internal`: what a caller of the contract may expect of the operation. Optional; an operation without one is `internal`. |
| `deprecated` | alone or as `deprecated: "note"`: marks the method and its handler `#[deprecated]`. Optional. |

### Object graphs

```rust
mod library {
    use fractic_aws_dynamo::{dynamo_object, IdLogic, NestingLogic};
    use fractic_crate_scaffolding::crud_scaffolding;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize, Clone, Default)]
    pub struct ShelfData {
        pub label: String,
    }
    dynamo_object!(Shelf, ShelfData, "SHELF", IdLogic::UuidV4, NestingLogic::Root);

    #[derive(Debug, Serialize, Deserialize, Clone, Default)]
    pub struct BookData {
        pub title: String,
    }
    dynamo_object!(
        Book,
        BookData,
        "BOOK",
        IdLogic::UuidV4,
        NestingLogic::InlineChildOf("SHELF")
    );

    crud_scaffolding!(
        LibraryCrudRepository;

        root Shelf {
            unordered_children: Book
        }
        unordered Book {
            parent: Shelf
        }
    );
}
# fn main() {}
```

An object is declared with its kind: `root`, `unordered`, `ordered`, `batch`,
`singleton` or `indexed_singleton`, each of which selects the
`fractic-aws-dynamo` `Manage*` type the object is managed through, or
`phantom` for a parent that is never stored. A relation is written on both
sides: the child names its `parent` (several are allowed) and the parent
lists the child under `<kind>_children`. `ordered` and `batch` objects need a
parent. The prefix `archive` (`archive singleton Draft { … }`) places an
object in a second table.

The invocation above generates:

- The trait `LibraryCrudRepository`, with one method per stored object
  (`manage_shelf()`, `manage_book()`) that returns its `Manage*` type, and
  `impl ParentOf<Book> for Shelf`.
- `generate_library_crud_repository_impl!(Ctx => table, Algorithms)`, which
  defines `LibraryCrudRepositoryImpl` and its `new(&Ctx)`. `table` is the
  method of the context that returns the table's name, and `Algorithms` is
  the application's `DynamoCrudAlgorithms`, built with
  `Algorithms::new(Arc<DynamoUtil>)`. With archived objects the forms are
  `(table, archive_table)` and `Algorithms::new(main, archive)`. A context
  trait is written `dyn View`. This macro can be invoked only in the crate
  that defines the repository.
- `generate_library_crud_repository_handlers!`, which works as for
  `repository_scaffolding!` and defines
  `manage_shelf_handler(CrudOperation<Shelf>)` and
  `manage_book_handler(CrudOperation<Book>)`: what a `Crud` or `OwnedCrud` route
  of `fractic-aws-apigateway` takes.
- `generate_library_crud_repository_annotations!(Ctx => accessor)`, which
  defines the traits `ShelfCrud` and `BookCrud` and implements them for the
  objects. Their methods reach the repository through
  `ctx.accessor().await?`, for example `Shelf::list(ctx)` and
  `shelf.add_book(ctx, data)`.
- The module `library_crud_repository_contract`, whose operations are named
  `<object>.<operation>`, such as `book.create`.

### What the invoking crate needs

- The expansions name other crates by absolute path, so the crate that
  invokes a macro has them among its own dependencies:

  | Macro | Dependencies |
  | --- | --- |
  | `repository_scaffolding!` | `fractic-crate-scaffolding`, `fractic-server-error`, `async-trait`, `serde` with `derive`, `serde_json` |
  | `crud_scaffolding!` | `fractic-crate-scaffolding`, `fractic-server-error`, `fractic-aws-dynamo`, `fractic-aws-apigateway`, `serde` with `derive`, `serde_json`, `futures-util` |

  The generated handler and annotation macros expand in the crate that
  invokes them, which needs these dependencies as well.
- Invoke the scaffolding macros in a module, not in the crate root, where
  the exported handler macro collides with its own re-export.
- Another crate reaches the generated handler and annotation macros at the
  root of the crate that defines the repository
  (`my_api::generate_notes_repository_handlers!`). That crate itself reaches
  them through the module that invoked the scaffolding macro
  (`notes::generate_notes_repository_handlers!`), because inside a crate the
  compiler rejects the root path of a `#[macro_export]` macro that a macro
  expansion defined.

## Status

Beta. The interface is the crate root: every public name is imported as
`fractic_crate_scaffolding::<Name>`. It can still change between versions.
