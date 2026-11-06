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
    assert!(
        ci_yaml.contains("http://127.0.0.1:4040/api/cascade/dispatch"),
        "CI workflow must notify Kombinat cascade daemon on release"
    );
    assert!(
        ci_yaml.contains("-X DELETE") && ci_yaml.contains("${PRIMARY_ALIAS}/${DEST_NAME}"),
        "CI workflow must clear PRIMARY_ALIAS alias via DELETE before PUT"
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

#[test]
fn test_ci_workflow_segregates_channels_and_aliases() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        ci_yaml.contains("PRIMARY_ALIAS=\"latest-dev\""),
        "CI workflow must define PRIMARY_ALIAS as latest-dev for nightly channel"
    );
    assert!(
        ci_yaml.contains("PRIMARY_ALIAS=\"latest\""),
        "CI workflow must define PRIMARY_ALIAS as latest for stable channel"
    );
    assert!(
        ci_yaml.contains("NAMED_ALIAS=\"${BASE_VERSION}-dev\""),
        "CI workflow must define NAMED_ALIAS as BASE_VERSION-dev for nightly channel"
    );
    assert!(
        ci_yaml.contains("NAMED_ALIAS=\"${BASE_VERSION}\""),
        "CI workflow must define NAMED_ALIAS as BASE_VERSION for stable channel"
    );
}

#[test]
fn test_ci_workflow_restricts_staticlib_build_to_pure_lib() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        ci_yaml
            .contains("cargo zigbuild --release --target \"$TARGET\" --lib --no-default-features"),
        "CI workflow must build staticlibs restricting to pure lib without default features"
    );
}

#[test]
fn test_ci_workflow_rejects_unrestricted_build() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        !ci_yaml.contains("cargo zigbuild --release --target \"$TARGET\" ||"),
        "CI workflow must not execute unrestricted zigbuild without --lib and --no-default-features"
    );
}

