//! Static coverage declarations alongside executable implementation and tests.

/// Addition functionality for callers that need a non-overflowing `u32` sum.
#[reqif_macros::spec(
    id = "REQ-DEMO-USER-ADD",
    type = "TYPE-DEMO-REQUIREMENT",
    values(text = "The crate shall provide users with addition of two u32 operands.")
)]
#[reqif_macros::relation(
    id = "REL-DEMO-SWS-REFINES-USER",
    type = "TYPE-DEMO-REFINES",
    source = "SWS-DEMO-ADD",
    target = "REQ-DEMO-USER-ADD"
)]
pub mod addition {
    /// Adds two `u32` operands without overflow by returning their sum as `u64`.
    #[reqif_macros::spec(
        id = "SWS-DEMO-ADD",
        type = "TYPE-DEMO-REQUIREMENT",
        values(text = "Adder shall return the sum of two u32 operands as a u64 without overflow.")
    )]
    pub struct Adder;

    impl Adder {
        #[reqif_coverage_demo_macros::implements("SWS-DEMO-ADD")]
        pub fn add(left: u32, right: u32) -> u64 {
            u64::from(left) + u64::from(right)
        }
    }

    #[cfg(test)]
    #[test]
    #[reqif_coverage_demo_macros::tests("SWS-DEMO-ADD")]
    fn adds_without_overflow() {
        assert_eq!(Adder::add(2, 3), 5);
        assert_eq!(Adder::add(0, 0), 0);
        assert_eq!(Adder::add(u32::MAX, u32::MAX), 8_589_934_590);
    }
}

pub use addition::Adder;
