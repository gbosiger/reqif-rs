//! Requirements authored with generated Eclipse S-Core declaration macros.

use score_demo_macros::{testcase, tool_req};

#[tool_req(
    id = "tool_req__resource_loader",
    title = "Resource loader",
    content = "The resource loader shall accept compact TOML inputs.",
    version = 1,
    safety = "QM",
    security = "NO",
    testcovered = "YES"
)]
pub fn load_resource(input: &str) -> bool {
    !input.is_empty()
}

#[testcase(
    id = "testcase__resource_loader__loads_toml",
    name = "loads_toml",
    file = "src/lib.rs",
    result = "passed",
    version = 1,
    fully_verifies = ["tool_req__resource_loader"],
)]
#[test]
fn loads_toml() {
    assert!(load_resource("[reqif]"));
}
