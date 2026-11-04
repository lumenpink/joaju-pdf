//! Test ensuring CI workflow is configured for canonical registry and segregated alias uploads.

#[test]
fn test_ci_workflow_contains_segregated_primary_alias_upload() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        ci_yaml.contains("generic/joaju-pdf-static/${PRIMARY_ALIAS}/${DEST_NAME}"),
        "CI workflow must publish staticlibs under PRIMARY_ALIAS placeholder"
    );
    assert!(
        !ci_yaml.contains("generic/joaju-pdf-static/latest/${DEST_NAME}"),
        "CI workflow must not hardcode latest alias directly"
    );
    // Red test verification condition for phase 4
    assert!(
        ci_yaml.contains("PRIMARY_ALIAS=\"latest-dev-v2\""),
        "Must verify CI alias specification in phase 4"
    );
}
