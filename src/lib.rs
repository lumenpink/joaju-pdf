//! # Joaju PDF
//!
//! High-performance Typst to PDF compilation engine in Rust and static C-ABI library.
//! Embeds Typst compiler, layout algorithms, font resolution, and PDF byte generation.

use typst_as_lib::TypstEngine;

/// Canonical SemVer version of the crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod ffi;

pub use ffi::*;

/// Compiles a standalone Typst source string directly to PDF bytes.
pub fn compile_typst_to_pdf(typst_code: &str) -> Result<Vec<u8>, String> {
    compile_typst_to_pdf_with_assets(typst_code, vec![])
}

/// Compiles Typst source string with virtual assets (images, fonts, templates) to PDF bytes.
/// Automatically detects and registers `.typ` assets as virtual sources for `#import` and `#include`.
pub fn compile_typst_to_pdf_with_assets(
    typst_code: &str,
    assets: Vec<(&str, &[u8])>,
) -> Result<Vec<u8>, String> {
    compile_typst_with_resolvers(typst_code, &[], &assets)
}

/// Compiles Typst source string with both additional source files and binary assets to PDF bytes.
pub fn compile_typst_with_resolvers(
    typst_code: &str,
    extra_sources: &[(&str, &str)],
    binary_assets: &[(&str, &[u8])],
) -> Result<Vec<u8>, String> {
    let mut sources = vec![("main.typ", typst_code)];
    for &(name, content) in extra_sources {
        sources.push((name, content));
    }

    // Register virtual .typ assets as additional sources
    let mut typ_source_strings = Vec::new();
    for &(name, bytes) in binary_assets {
        if name.ends_with(".typ") {
            if let Ok(content_str) = std::str::from_utf8(bytes) {
                typ_source_strings.push((name, content_str));
            }
        }
    }
    for (name, content_str) in &typ_source_strings {
        sources.push((*name, *content_str));
    }

    let mut assets = vec![];
    for &(name, bytes) in binary_assets {
        assets.push((name, bytes));
    }

    let engine = TypstEngine::builder()
        .search_fonts_with(typst_as_lib::typst_kit_options::TypstKitFontOptions::default())
        .with_static_source_file_resolver(sources)
        .with_static_file_resolver(assets)
        .build();

    let doc: typst_layout::PagedDocument = engine
        .compile("main.typ")
        .output
        .map_err(|e| format!("Typst compilation error: {:?}", e))?;

    let pdf = typst_pdf::pdf(&doc, &Default::default())
        .map_err(|e| format!("Typst PDF generation error: {:?}", e))?;

    Ok(pdf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_minimal_typst() {
        let typst = "= Hello from Joaju PDF\nThis is a minimal document.";
        let res = compile_typst_to_pdf(typst);
        assert!(res.is_ok(), "Compilation failed: {:?}", res.err());
        let pdf = res.unwrap();
        assert!(
            pdf.starts_with(b"%PDF-"),
            "Output does not start with PDF header"
        );
        assert!(pdf.len() > 100, "PDF output is too small");
    }

    #[test]
    fn test_compile_typst_with_imported_typ_asset() {
        let imported = "#let hello() = [Hello from imported]";
        let main = "#import \"imported.typ\": hello\n#hello()";
        let res = super::compile_typst_to_pdf_with_assets(
            main,
            vec![("imported.typ", imported.as_bytes())],
        );
        assert!(
            res.is_ok(),
            "Compilation with imported .typ asset failed: {:?}",
            res.err()
        );
        let pdf = res.unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
    }
}
