//! Execute the actual GUI custody implementation without starting Tauri/GUI on
//! Debian. Native Windows coverage uses the real desktop crate's same module.
#[cfg(not(windows))]
#[path = "../../desktop/src-tauri/src/saved_state.rs"]
mod saved_state;
