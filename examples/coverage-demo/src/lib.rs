//! Static coverage declarations alongside executable implementation and tests.

use reqif_coverage_demo_macros::implements;
#[cfg(test)]
use reqif_coverage_demo_macros::tests;

#[reqif_macros::reqif_spec(
    id = "REQ-DEMO-ADD",
    type = "TYPE-DEMO-REQUIREMENT",
    values(text = "Adder shall return the sum of two u32 operands as a u64 without overflow.")
)]
pub struct Adder;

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
