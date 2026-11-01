use joaju_pdf::{compile_typst_to_pdf, compile_typst_to_pdf_with_assets};

#[test]
fn test_typ_asset_resolution() {
    let imported = "#let greet(name) = [Ola, #name!]";
    let main = "#import \"helper.typ\": greet\n#greet(\"Lilya\")";
    let assets = vec![("helper.typ", imported.as_bytes())];

    let result = compile_typst_to_pdf_with_assets(main, assets);
    assert!(
        result.is_ok(),
        "Failed to resolve .typ asset: {:?}",
        result.err()
    );
    let bytes = result.unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
}

#[test]
fn test_empty_asset_compilation() {
    let main = "= Minimal Document";
    let result = compile_typst_to_pdf(main);
    assert!(result.is_ok());
}

#[test]
fn test_non_utf8_typ_asset_is_ignored() {
    let main = "= Valid Typst";
    let invalid_bytes = vec![0xFF, 0xFE, 0xFD];
    let assets = vec![("invalid.typ", invalid_bytes.as_slice())];
    let result = compile_typst_to_pdf_with_assets(main, assets);
    assert!(result.is_ok());
}
