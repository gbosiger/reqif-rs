//! TOML authoring support is not implemented yet. The tests below keep the
//! documented authoring format structurally valid while the lowerer is designed.

#[cfg(test)]
mod tests {
    fn authoring_example() -> &'static str {
        include_str!("../../../AGENTS.md")
            .split_once("```toml\n")
            .unwrap()
            .1
            .split_once("```")
            .unwrap()
            .0
    }

    #[test]
    fn documented_example_preserves_containment() {
        let document: toml::Table = authoring_example().parse().unwrap();
        let content = &document["reqif"]["content"];
        let datatypes = &content["datatypes"];
        assert!(datatypes.get("specified_values").is_none());
        let literals = datatypes["enumeration"][0]["specified_values"]
            .as_array()
            .unwrap();
        assert_eq!(literals.len(), 2);
        assert_eq!(literals[0]["identifier"].as_str(), Some("ENUM-DRAFT"));
        assert_eq!(literals[1]["identifier"].as_str(), Some("ENUM-APPROVED"));

        let types = &content["spec_types"];
        assert!(types.get("attributes").is_none());
        let attributes = types["spec_object_types"][0]["attributes"]
            .as_array()
            .unwrap();
        assert_eq!(attributes.len(), 4);
        assert_eq!(
            attributes[0]["identifier"].as_str(),
            Some("ATTR-DESCRIPTION")
        );
        assert!(types["specification_types"][0].get("attributes").is_none());
        assert_eq!(
            content["specifications"][0]["hierarchy"][0]["children"][0]["object"].as_str(),
            Some("REQ-002")
        );
    }

    #[test]
    fn additional_owners_do_not_capture_previous_children() {
        let source = format!(
            r#"{}
[[reqif.content.datatypes.enumeration]]
identifier = "DT-SECOND"
[[reqif.content.datatypes.enumeration.specified_values]]
identifier = "ENUM-SECOND"
key = 1

[[reqif.content.spec_types.spec_object_types]]
identifier = "TYPE-SECOND"
[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-SECOND"
datatype = "DT-SECOND"
"#,
            authoring_example()
        );
        let document: toml::Table = source.parse().unwrap();
        let content = &document["reqif"]["content"];
        let enumerations = content["datatypes"]["enumeration"].as_array().unwrap();
        assert_eq!(enumerations.len(), 2);
        assert_eq!(
            enumerations[0]["specified_values"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            enumerations[1]["specified_values"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            enumerations[1]["specified_values"][0]["identifier"].as_str(),
            Some("ENUM-SECOND")
        );
        let types = content["spec_types"]["spec_object_types"]
            .as_array()
            .unwrap();
        assert_eq!(types.len(), 2);
        assert_eq!(types[0]["attributes"].as_array().unwrap().len(), 4);
        assert_eq!(types[1]["attributes"].as_array().unwrap().len(), 1);
        assert_eq!(
            types[1]["attributes"][0]["identifier"].as_str(),
            Some("ATTR-SECOND")
        );
    }
}
