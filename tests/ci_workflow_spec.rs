//! Test ensuring CI workflow is configured for canonical registry and latest alias uploads.

#[test]
fn test_ci_workflow_contains_latest_upload() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        ci_yaml.contains("generic/joaju-pdf-static/latest/${DEST_NAME}"),
        "CI workflow must publish staticlibs under latest alias"
    );
    assert!(
        ci_yaml.contains("http://127.0.0.1:4040/api/cascade/dispatch"),
        "CI workflow must notify Kombinat cascade daemon on release"
    );
    assert!(
        ci_yaml.contains("-X DELETE") && ci_yaml.contains("latest/${DEST_NAME}"),
        "CI workflow must clear latest alias via DELETE before PUT"
    );
    assert!(
        !ci_yaml.contains("[ \"$HTTP_CODE\" = \"409\" ]"),
        "CI workflow must not tolerate HTTP 409 on latest alias without update"
    );
    assert!(
        ci_yaml.contains("http://172.17.0.1:4040/api/cascade/dispatch"),
        "CI workflow must include docker bridge fallback for Kombinat"
    );
    assert!(
        !ci_yaml.contains("Sovereign"),
        "CI workflow must purge imperialist terminology"
    );
    assert!(
        ci_yaml.contains("Publish Crate & Staticlib Generic Package"),
        "CI workflow job name must be consistent"
    );
}
