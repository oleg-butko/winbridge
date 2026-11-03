// Production binaries use this thin facade; metadata never enters the runtime dependency graph.
#[cfg(not(test))]
pub use winbridge_controller_runtime::*;

// Keep the original package's --lib validation entry point without executing
// duplicate unit suites in the reusable runtime package.
#[cfg(test)]
include!("lib.rs");
