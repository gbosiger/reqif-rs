pub mod authoring;
pub mod cursor;

/// A compiler-visible handle emitted by `reqif_macros::reqif!`.
/// Domain validation happens during authoring resolution, not constant evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub id: &'static str,
}
pub mod events;
pub mod loader;
pub mod model;
pub mod source;
pub mod store;

/// Embeds a TOML requirements fragment in Rust source without runtime work.
///
/// The `reqif-rust` collector reads qualified `reqif_core::requirements!`
/// invocations containing a raw string literal. Rust compilation does not
/// validate that TOML; run the requirements loader/checks as part of CI.
#[macro_export]
macro_rules! requirements {
    ($fragment:literal $(,)?) => {};
}
