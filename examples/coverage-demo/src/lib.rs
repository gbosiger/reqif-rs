//! Static coverage declarations alongside executable implementation and tests.

use reqif_coverage_demo_macros::implements;
#[cfg(test)]
use reqif_coverage_demo_macros::tests;

/// Adds two `u32` operands without overflow and exposes its ReqIF requirement.
#[::reqif_macros::spec(
    id = "REQ-DEMO-ADD",
    type = "TYPE-DEMO-REQUIREMENT",
    values(text = "Adder shall return the sum of two u32 operands as a u64 without overflow.")
)]
pub struct Adder;

/// Records the verification requirement for the addition behavior.
#[reqif_macros::spec(
    id = "REQ-DEMO-ADD-VERIFICATION",
    type = "TYPE-DEMO-REQUIREMENT",
    values(text = "Adder addition behavior shall be verified for ordinary and boundary operands.")
)]
pub struct AdderVerification;

/// Connects the addition requirement to its verification requirement.
#[reqif_macros::relation(
    id = "REL-DEMO-ADD-VERIFIED-BY",
    type = "TYPE-DEMO-VERIFIED-BY",
    source = "REQ-DEMO-ADD",
    target = "REQ-DEMO-ADD-VERIFICATION"
)]
pub fn addition_requirement_verification() {}

impl Adder {
    #[implements("REQ-DEMO-ADD")]
    pub fn add(left: u32, right: u32) -> u64 {
        u64::from(left) + u64::from(right)
    }
}

#[cfg(test)]
#[test]
#[tests("REQ-DEMO-ADD")]
fn adds_without_overflow() {
    assert_eq!(Adder::add(2, 3), 5);
    assert_eq!(Adder::add(0, 0), 0);
    assert_eq!(Adder::add(u32::MAX, u32::MAX), 8_589_934_590);
}
