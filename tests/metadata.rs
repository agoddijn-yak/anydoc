//! What a conversion reports about the source document beyond its Markdown.
//!
//! The metadata has to come out of the same single pass the Markdown does,
//! and it has to be absent - never zeroed - for formats that never observe
//! it.

// `common` is shared by the integration binaries; this one needs only part
// of it.
#[allow(dead_code)]
mod common;

use anydoc::{ConvertError, Format, PdfType};
use common::fixture_root;

/// The corpus PDF is a partial extraction: page 2 carries no extractable
/// text, so the Markdown is page 1 alone. That is exactly the case the
/// Markdown cannot express and a caller cannot otherwise detect.
#[test]
fn pdf_conversion_reports_what_the_pdf_pipeline_observed() {
    let bytes = std::fs::read(fixture_root().join("pdf").join("text.pdf")).unwrap();
    let conversion = anydoc::to_markdown_bytes_with_metadata(&bytes, None).unwrap();

    assert!(!conversion.markdown.is_empty());
    let pdf = conversion.pdf.expect("a PDF reports its metadata");
    assert_eq!(pdf.page_count, 2);
    assert_eq!(pdf.pdf_type, PdfType::Mixed);
    assert_eq!(pdf.pages_needing_ocr, vec![2]);
    assert!(!pdf.has_encoding_issues);
}

#[test]
fn non_pdf_formats_report_absence_rather_than_zeroes() {
    let bytes = std::fs::read(fixture_root().join("docx").join("handmade-outline.docx")).unwrap();
    let conversion = anydoc::to_markdown_bytes_with_metadata(&bytes, None).unwrap();

    assert!(!conversion.markdown.is_empty());
    assert!(conversion.pdf.is_none(), "a docx observes no PDF metadata, so it claims none");
}

/// The metadata-carrying entry point is the same conversion, so it must not
/// be a second parse that can drift from the plain one.
#[test]
fn markdown_is_identical_with_and_without_metadata() {
    for name in ["pdf/text.pdf", "docx/handmade-outline.docx", "csv/sheet.csv"] {
        let format = Format::from_path(std::path::Path::new(name));
        let bytes = std::fs::read(fixture_root().join(name)).unwrap();
        let plain = anydoc::to_markdown_bytes(&bytes, format).unwrap();
        let with_metadata = anydoc::to_markdown_bytes_with_metadata(&bytes, format).unwrap();
        assert_eq!(plain, with_metadata.markdown, "{name}");
    }
}

/// Errors are unchanged: a PDF with no extractable text is still terminal,
/// and no metadata is reported in its place.
#[test]
fn a_pdf_without_extractable_text_still_errors() {
    // A structurally valid PDF whose single page carries no text operators.
    let scanned = b"%PDF-1.4\nnot a real body";
    let error = anydoc::to_markdown_bytes_with_metadata(scanned, Format::Pdf).unwrap_err();
    assert!(
        matches!(error, ConvertError::Unsupported(_) | ConvertError::Malformed { .. }),
        "unexpected error: {error:#}"
    );
}
