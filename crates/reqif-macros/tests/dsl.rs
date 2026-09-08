use reqif_macros::{implements, reqif, tests};

const MY_REQ: reqif_core::Requirement = reqif! {
    id: "REQ-001", type: "SOT-REQ",
    values: {text: "login", priority: 1, enabled: true, weight: 0.5}
};

#[implements(MY_REQ)]
fn implementation() -> &'static str {
    reqif! { id: "STATEMENT", type: "SOT-REQ" };
    let local = reqif! { id: r"LOCAL", values: {minimum: -9223372036854775808} };
    local.id
}

struct Service;
impl Service {
    // A syntax-only annotation deliberately does not require Rust name resolution.
    #[implements(some_module::SYMBOL)]
    fn run() -> &'static str {
        implementation()
    }
}

// This would not compile as a Rust test: the annotation must preserve the item.
#[tests("REQ-001")]
fn evidence(input: usize) -> usize {
    input
}

#[test]
#[tests(MY_REQ)]
fn expressions_and_annotations_preserve_rust_behavior() {
    assert_eq!(MY_REQ.id, "REQ-001");
    assert_eq!(Service::run(), "LOCAL");
    assert_eq!(evidence(42), 42);
}
