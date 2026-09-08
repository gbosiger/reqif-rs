//! Generic ReqIF declarations alongside ordinary application code.

/// Addition functionality exposed to application users.
///
/// <!-- ReqIF declaration used by static collection.
/// ```reqif-spec
/// id = "REQ-GENERIC-USER-ADD"
/// type = "TYPE-GENERIC-REQUIREMENT"
/// values = { statement = "The crate shall provide users with addition of two u32 operands." }
/// ```
/// -->
///
/// Requirement: `REQ-GENERIC-USER-ADD`
pub mod addition {
    /// Adds two `u32` operands without overflow by returning their sum as `u64`.
    ///
    /// <!-- ReqIF declaration used by static collection.
    /// ```reqif-spec
    /// id = "REQ-GENERIC-SOFTWARE-ADD"
    /// type = "TYPE-GENERIC-REQUIREMENT"
    /// values = { statement = "Adder shall return the sum of two u32 operands as a u64 without overflow." }
    /// ```
    /// -->
    ///
    /// Requirement: `REQ-GENERIC-SOFTWARE-ADD`
    pub struct Adder;

    impl Adder {
        /// Returns the non-overflowing sum of two operands.
        ///
        /// <!-- ReqIF declaration used by static collection.
        /// ```reqif-relation
        /// id = "REL-GENERIC-SOFTWARE-REFINES-USER"
        /// type = "TYPE-GENERIC-REFINES"
        /// source = "REQ-GENERIC-SOFTWARE-ADD"
        /// target = "REQ-GENERIC-USER-ADD"
        /// ```
        /// -->
        ///
        /// ReqIF IDs: relation `REL-GENERIC-SOFTWARE-REFINES-USER`, source
        /// `REQ-GENERIC-SOFTWARE-ADD`, target `REQ-GENERIC-USER-ADD`.
        pub fn add(left: u32, right: u32) -> u64 {
            u64::from(left) + u64::from(right)
        }
    }
}

pub use addition::Adder;
