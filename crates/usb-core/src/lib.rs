//! Universal Sync Bridge core engine.
//!
//! App-agnostic core. See `PROJECT_BIBLE.md` for the architecture and
//! `TASKS.md` for the build order.
//!
//! Modules here are intentionally empty skeletons until their tasks are
//! picked up (T1.x). Each module will grow as its task is implemented.

#![deny(warnings)]
#![warn(missing_docs)]

pub mod change_log;
pub mod conflict;
pub mod encryption;
pub mod snapshot;
pub mod storage;
pub mod version_history;

/// Crate version, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::VERSION;

    #[test]
    fn version_is_set() {
        assert!(!VERSION.is_empty());
    }
}
