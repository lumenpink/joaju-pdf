use std::fs;
use std::path::Path;

#[test]
fn test_ci_workflow_has_segregated_dev_aliases() {
    let ci_path = Path::new(".forgejo/workflows/ci.yml");
    assert!(
        ci_path.exists(),
        "CI workflow .forgejo/workflows/ci.yml must exist"
    );

    let content = fs::read_to_string(ci_path).expect("Failed to read ci.yml");

    assert!(
        content.contains("latest-dev"),
        "CI workflow must publish to latest-dev alias for non-tag builds"
    );
    assert!(
        content.contains("${BASE_VERSION}-dev"),
        "CI workflow must publish to ${{BASE_VERSION}}-dev alias for non-tag builds"
    );
}
