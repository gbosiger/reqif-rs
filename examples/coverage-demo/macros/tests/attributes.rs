use reqif_coverage_demo_macros::{implements, tests};

#[implements("REQ")]
#[derive(Debug, PartialEq)]
struct Application(u32);

impl Application {
    #[reqif_coverage_demo_macros::implements("REQ")]
    pub const fn value(&self) -> u32 {
        self.0
    }
}

// This remains callable without being registered as a Rust test.
#[tests("REQ")]
fn evidence(value: u32) -> Application {
    Application(value)
}

#[test]
#[reqif_coverage_demo_macros::tests("REQ")]
fn annotations_preserve_application_items() {
    const VALUE: u32 = Application(7).value();
    assert_eq!(evidence(VALUE), Application(7));
}
