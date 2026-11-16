//! Generated GraphQL types partitioned into domain submodules:
//! - `scalars`: GraphQL custom scalar wrappers
//! - `enums`: GraphQL Enum types and value converters
//! - `inputs`: GraphQL InputObject types
//! - `objects`: GraphQL Output types, SimpleObjects, Unions, and Interfaces
//! - `roots`: GenQuery and GenMutation fallback stubs

pub mod enums;
pub mod inputs;
pub mod objects;
pub mod roots;
pub mod scalars;

// Re-export all types so existing callers continue to work seamlessly.
pub use enums::*;
pub use inputs::*;
pub use objects::*;
pub use roots::*;
pub use scalars::*;
