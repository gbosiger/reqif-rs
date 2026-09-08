use reqif_coverage_demo_macros::{implements, specifies};

#[implements("REQ")]
#[derive(Debug, PartialEq)]
struct Application(u32);

impl Application {
    #[reqif_coverage_demo_macros::implements("REQ")]
    pub const fn value(&self) -> u32 {
        self.0
    }
}

#[specifies(id = "REQ", values(text = "Requirement evidence."))]
struct Requirement;

#[reqif_coverage_demo_macros::tests("REQ", "OTHER")]
fn annotations_preserve_application_items() {
    const VALUE: u32 = Application(7).value();
    let _ = Requirement;
    assert_eq!(Application(VALUE), Application(7));
}
