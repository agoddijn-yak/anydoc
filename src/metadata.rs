//! What a conversion observed about the source document, alongside its
//! Markdown.
//!
//! Only PDFs report anything today: pdf-inspector classifies a document while
//! it extracts, and that classification has nowhere to go once conversion
//! returns a bare `String`. Formats that parse through the document model
//! observe nothing of the kind, so they report absence rather than zeroes -
//! a page count of 0 would be indistinguishable from an empty document.

/// A conversion's Markdown, plus what the format observed about the source
/// document.
///
/// Returned by [`to_markdown_bytes_with_metadata`]; [`to_markdown_bytes`]
/// returns the same Markdown on its own.
///
/// [`to_markdown_bytes_with_metadata`]: crate::to_markdown_bytes_with_metadata
/// [`to_markdown_bytes`]: crate::to_markdown_bytes
#[derive(Debug)]
#[non_exhaustive]
pub struct Conversion {
    /// The GitHub-Flavored Markdown.
    pub markdown: String,
    /// What the PDF pipeline observed, and `None` for every other format,
    /// which observes none of it.
    pub pdf: Option<PdfMetadata>,
}

/// What [pdf-inspector] determined about a PDF in the course of converting
/// it. Costs nothing beyond the conversion itself: it is the same single
/// pass, reported instead of discarded.
///
/// [pdf-inspector]: https://github.com/firecrawl/pdf-inspector
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PdfMetadata {
    /// Pages in the document, whether or not their text was extractable.
    pub page_count: u32,
    /// How the document stores its content.
    pub pdf_type: PdfType,
    /// 1-indexed pages whose text was not extractable and would need OCR.
    /// Non-empty here means the Markdown is missing those pages: the rest of
    /// the document still converted.
    pub pages_needing_ocr: Vec<u32>,
    /// Broken font encodings were detected, so the extracted text may be
    /// garbled even though extraction succeeded.
    pub has_encoding_issues: bool,
}

/// How a PDF stores its content, which is what decides whether text
/// extraction can reach it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PdfType {
    /// Extractable text (the document carries text operators).
    TextBased,
    /// Scanned: images only, no text operators.
    Scanned,
    /// Mostly images, with minimal or no text.
    ImageBased,
    /// Text on some pages, image-heavy on others.
    Mixed,
}
