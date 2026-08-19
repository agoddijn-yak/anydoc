//! PDF via [pdf-inspector]: classification plus direct Markdown extraction.
//!
//! Unlike the other frontends, pdf-inspector emits Markdown itself, so PDFs
//! bypass the document model and the shared GFM writer. Scanned and
//! image-only PDFs need OCR, which is out of scope here; they error as
//! unsupported. Pages flagged for OCR in an otherwise text-based document
//! degrade with a log, consistent with the crate-wide recovery policy, and
//! are named in the [`PdfMetadata`] the conversion carries out with it -
//! logs are diagnostics, not something a caller can branch on.
//!
//! [pdf-inspector]: https://github.com/firecrawl/pdf-inspector

use crate::error::ConvertError;
use crate::metadata::{PdfMetadata, PdfType};
use pdf_inspector::PdfError;

pub fn to_markdown(bytes: &[u8]) -> Result<(String, PdfMetadata), ConvertError> {
    let result = pdf_inspector::process_pdf_mem(bytes).map_err(map_error)?;
    if !result.pages_needing_ocr.is_empty() {
        log::warn!(
            "{} of {} pages need OCR and were not extracted",
            result.pages_needing_ocr.len(),
            result.page_count
        );
    }
    if result.has_encoding_issues {
        log::warn!("broken font encodings detected; extracted text may be garbled");
    }
    let metadata = PdfMetadata {
        page_count: result.page_count,
        pdf_type: result.pdf_type.into(),
        pages_needing_ocr: result.pages_needing_ocr,
        has_encoding_issues: result.has_encoding_issues,
    };
    match result.markdown {
        Some(mut markdown) if !markdown.trim().is_empty() => {
            if !markdown.ends_with('\n') {
                markdown.push('\n');
            }
            Ok((markdown, metadata))
        }
        _ => Err(ConvertError::Unsupported(format!(
            "PDF has no extractable text ({:?}, {} pages): OCR is required",
            metadata.pdf_type, metadata.page_count
        ))),
    }
}

impl From<pdf_inspector::PdfType> for PdfType {
    fn from(pdf_type: pdf_inspector::PdfType) -> Self {
        match pdf_type {
            pdf_inspector::PdfType::TextBased => PdfType::TextBased,
            pdf_inspector::PdfType::Scanned => PdfType::Scanned,
            pdf_inspector::PdfType::ImageBased => PdfType::ImageBased,
            pdf_inspector::PdfType::Mixed => PdfType::Mixed,
        }
    }
}

fn map_error(e: PdfError) -> ConvertError {
    match e {
        PdfError::Encrypted => ConvertError::Encrypted,
        PdfError::Io(e) => ConvertError::Io(e),
        PdfError::NotAPdf(detail) => ConvertError::malformed(format!("not a PDF: {detail}")),
        PdfError::InvalidStructure => ConvertError::malformed("invalid PDF structure"),
        PdfError::Parse(detail) => ConvertError::malformed(detail),
    }
}
