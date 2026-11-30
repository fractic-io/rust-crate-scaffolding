use std::sync::Arc;

use fractic_crate_scaffolding::contract::{OperationClass, ValueShape};
use serde_json::json;

#[deny(deprecated)]
mod fixture {
    use fractic_crate_scaffolding::repository_scaffolding;

    repository_scaffolding!(
        TestRepository;

        function echo {
            class: read
            input: {
                value: String,
            }
            output: {
                value: String,
            }
        }
        function legacy_echo {
            deprecated: "use echo instead"
            input: {
                value: String,
            }
            output: {
                value: String,
            }
        }
        function join_seven {
            input: {
                a: String,
                b: String,
                c: String,
                d: String,
                e: String,
                f: String,
                g: String,
            }
            output: {
                value: String,
            }
        }
    );

    pub struct TestRepositoryImpl;

    #[async_trait::async_trait]
    impl TestRepository for TestRepositoryImpl {
        async fn echo(&self, value: String) -> Result<String, fractic_server_error::ServerError> {
            Ok(value)
        }

        async fn legacy_echo(
            &self,
            value: String,
        ) -> Result<String, fractic_server_error::ServerError> {
            Ok(value)
        }

        async fn join_seven(
            &self,
            a: String,
            b: String,
            c: String,
            d: String,
            e: String,
            f: String,
            g: String,
        ) -> Result<String, fractic_server_error::ServerError> {
            Ok([a, b, c, d, e, f, g].concat())
        }
    }

    generate_test_repository_handlers!(::std::sync::Arc::new(TestRepositoryImpl));
}

// A repository with no functions is the resource layout's empty slot (a
// secondary access repository that has no operations yet).
mod empty_fixture {
    use fractic_crate_scaffolding::repository_scaffolding;

    repository_scaffolding!(EmptyRepository;);

    pub struct EmptyRepositoryImpl;

    impl EmptyRepository for EmptyRepositoryImpl {}
}

use empty_fixture::{EmptyRepositoryImpl, empty_repository_contract};
use fixture::{TestRepositoryImpl, test_repository_contract};

#[tokio::test]
async fn generated_contract_describes_and_dispatches_the_repository() {
    assert_eq!(test_repository_contract::DESCRIPTOR.name, "test");
    assert_eq!(
        test_repository_contract::DESCRIPTOR.operations[0].class,
        OperationClass::Read
    );
    assert_eq!(
        test_repository_contract::DESCRIPTOR.operations[0]
            .input
            .shape,
        ValueShape::Object
    );

    let output = test_repository_contract::dispatch(
        Arc::new(TestRepositoryImpl),
        "echo",
        json!({ "value": "hello" }),
    )
    .await
    .unwrap();

    assert_eq!(output, json!({ "value": "hello" }));
}

#[tokio::test]
async fn generated_contract_rejects_unknown_operations() {
    let error = test_repository_contract::dispatch(
        Arc::new(TestRepositoryImpl),
        "missing",
        serde_json::Value::Null,
    )
    .await
    .unwrap_err();

    assert!(error.to_string().contains("has no operation `missing`"));
}

#[tokio::test]
async fn generated_contract_of_an_empty_repository_rejects_every_operation() {
    assert_eq!(empty_repository_contract::DESCRIPTOR.name, "empty");
    assert!(empty_repository_contract::DESCRIPTOR.operations.is_empty());

    let error = empty_repository_contract::dispatch(
        Arc::new(EmptyRepositoryImpl),
        "missing",
        serde_json::Value::Null,
    )
    .await
    .unwrap_err();

    assert!(error.to_string().contains("has no operation `missing`"));
}

#[tokio::test]
async fn generated_contract_dispatches_deprecated_operations() {
    assert!(test_repository_contract::DESCRIPTOR.operations[1].deprecated);

    let output = test_repository_contract::dispatch(
        Arc::new(TestRepositoryImpl),
        "legacy-echo",
        json!({ "value": "hello" }),
    )
    .await
    .unwrap();

    assert_eq!(output, json!({ "value": "hello" }));
}

// Seven input fields plus `&self` exceed clippy's `too_many_arguments` limit,
// which the generated trait method allows.
#[tokio::test]
async fn generated_contract_dispatches_an_operation_with_seven_inputs() {
    let output = test_repository_contract::dispatch(
        Arc::new(TestRepositoryImpl),
        "join-seven",
        json!({ "a": "a", "b": "b", "c": "c", "d": "d", "e": "e", "f": "f", "g": "g" }),
    )
    .await
    .unwrap();

    assert_eq!(output, json!({ "value": "abcdefg" }));
}

// The handler of a deprecated operation stays deprecated for its callers, and
// compiles inside the `deny(deprecated)` fixture although it calls that
// operation.
#[tokio::test]
#[allow(deprecated, reason = "calls the handler of a deprecated operation")]
async fn generated_handlers_call_the_repository() {
    let echo = fixture::echo_handler(serde_json::from_value(json!({ "value": "hello" })).unwrap())
        .await
        .unwrap();
    let legacy =
        fixture::legacy_echo_handler(serde_json::from_value(json!({ "value": "hello" })).unwrap())
            .await
            .unwrap();
    let joined = fixture::join_seven_handler(
        serde_json::from_value(
            json!({ "a": "a", "b": "b", "c": "c", "d": "d", "e": "e", "f": "f", "g": "g" }),
        )
        .unwrap(),
    )
    .await
    .unwrap();

    assert_eq!(echo.value, "hello");
    assert_eq!(legacy.value, "hello");
    assert_eq!(joined.value, "abcdefg");
}
