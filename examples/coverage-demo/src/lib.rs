//! Static coverage declarations alongside executable implementation and tests.

/// Addition functionality exposed to users.
/// ```reqif-spec
/// id = "SWS-DEMO-USER-ADD"
/// type = "TYPE-DEMO-REQUIREMENT"
/// values = { text = "The crate shall provide users with addition of two u32 operands." }
/// ```
pub mod addition {
    use reqif_coverage_demo_macros::implements;
    #[cfg(test)]
    use reqif_coverage_demo_macros::tests;

    /// Addition service.
    /// ```reqif-spec
    /// id = "SWRS-DEMO-ADD"
    /// type = "TYPE-DEMO-REQUIREMENT"
    /// values = { text = "Adder shall return the sum of two u32 operands as a u64 without overflow." }
    /// ```
    pub struct Adder;

    impl Adder {
        /// Returns the sum without narrowing the result.
        /// ```reqif-spec
        /// id = "SWRS-DEMO-RETURN"
        /// type = "TYPE-DEMO-REQUIREMENT"
        /// values = { text = "Adder shall preserve the full u32 addition result in its u64 return value." }
        /// ```
        #[implements("SWRS-DEMO-ADD")]
        pub fn add(left: u32, right: u32) -> u64 {
            u64::from(left) + u64::from(right)
        }
    }

    #[cfg(test)]
    #[tests("SWRS-DEMO-ADD", "SWRS-DEMO-RETURN")]
    fn adds_without_overflow() {
        assert_eq!(Adder::add(2, 3), 5);
        assert_eq!(Adder::add(0, 0), 0);
        assert_eq!(Adder::add(u32::MAX, u32::MAX), 8_589_934_590);
    }
}

pub use addition::Adder;
