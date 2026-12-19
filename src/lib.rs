//! DTLC - Device Trust Login Check
//! 
//! A reusable device trust verification library.

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version() -> &'static str {
    VERSION
}