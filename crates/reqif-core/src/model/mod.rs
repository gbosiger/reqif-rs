mod defs;
mod location;
pub mod nodes;
pub mod spec;

pub use defs::*;

pub const REQIF_SPEC_VERSION: &str = "1.2";

pub fn reqif_spec_version() -> &'static str {
    REQIF_SPEC_VERSION
}
