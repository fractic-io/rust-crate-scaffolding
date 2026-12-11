//! The crate's public interface. Every name a client imports is listed here
//! and reached at the crate root.

// The macros.
pub use fractic_crate_scaffolding_macros::{crud_scaffolding, repository_scaffolding};

// The contract a macro generates: its descriptors, and the functions its
// dispatch calls.
pub use fractic_repository_contract::{
    decode_input, decode_tagged_input, encode_output, require_no_input, unknown_operation,
    FieldDescriptor, OperationClass, OperationDescriptor, RepositoryDescriptor, ValueDescriptor,
    ValueShape,
};

// Errors.
pub use fractic_repository_contract::{
    InvalidRepositoryInput, RepositoryOutputSerializationFailure, UnknownRepositoryOperation,
};
