//! Node.js bindings for anydoc.

use napi::bindgen_prelude::*;
use napi_derive::napi;

mod document;

pub use document::*;

/// Input format, named after the extension that identifies it. Container
/// variants that share a parser (`.docm`, `.xlsm`, `.ppsx`, ...) map onto
/// these.
#[napi(string_enum)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
pub enum Format {
    doc,
    docx,
    odt,
    /// Converted with pdf-inspector, which emits Markdown directly:
    /// `toDocument` is unsupported for PDFs. Scanned or image-only PDFs
    /// (needing OCR) error as unsupported.
    pdf,
    ppt,
    pptx,
    rtf,
    epub,
    xlsx,
    ods,
    odp,
    csv,
}

impl From<Format> for anydoc::Format {
    fn from(format: Format) -> Self {
        match format {
            Format::doc => anydoc::Format::Doc,
            Format::docx => anydoc::Format::Docx,
            Format::odt => anydoc::Format::Odt,
            Format::pdf => anydoc::Format::Pdf,
            Format::ppt => anydoc::Format::Ppt,
            Format::pptx => anydoc::Format::Pptx,
            Format::rtf => anydoc::Format::Rtf,
            Format::epub => anydoc::Format::Epub,
            Format::xlsx => anydoc::Format::Excel,
            Format::ods => anydoc::Format::Ods,
            Format::odp => anydoc::Format::Odp,
            Format::csv => anydoc::Format::Csv,
        }
    }
}

impl From<anydoc::Format> for Format {
    fn from(format: anydoc::Format) -> Self {
        match format {
            anydoc::Format::Doc => Format::doc,
            anydoc::Format::Docx => Format::docx,
            anydoc::Format::Odt => Format::odt,
            anydoc::Format::Pdf => Format::pdf,
            anydoc::Format::Ppt => Format::ppt,
            anydoc::Format::Pptx => Format::pptx,
            anydoc::Format::Rtf => Format::rtf,
            anydoc::Format::Epub => Format::epub,
            anydoc::Format::Excel => Format::xlsx,
            anydoc::Format::Ods => Format::ods,
            anydoc::Format::Odp => Format::odp,
            anydoc::Format::Csv => Format::csv,
        }
    }
}

/// How a PDF stores its content, which is what decides whether text
/// extraction can reach it.
#[napi(string_enum)]
#[allow(non_camel_case_types)]
pub enum PdfType {
    /// Extractable text (the document carries text operators).
    textBased,
    /// Scanned: images only, no text operators.
    scanned,
    /// Mostly images, with minimal or no text.
    imageBased,
    /// Text on some pages, image-heavy on others.
    mixed,
}

impl From<anydoc::PdfType> for PdfType {
    fn from(pdf_type: anydoc::PdfType) -> Self {
        match pdf_type {
            anydoc::PdfType::TextBased => PdfType::textBased,
            anydoc::PdfType::Scanned => PdfType::scanned,
            anydoc::PdfType::ImageBased => PdfType::imageBased,
            anydoc::PdfType::Mixed => PdfType::mixed,
        }
    }
}

/// What the PDF pipeline determined about a PDF in the course of converting
/// it. Costs nothing beyond the conversion itself: it is the same single
/// pass, reported instead of discarded.
#[napi(object)]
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

impl From<anydoc::PdfMetadata> for PdfMetadata {
    fn from(metadata: anydoc::PdfMetadata) -> Self {
        PdfMetadata {
            page_count: metadata.page_count,
            pdf_type: metadata.pdf_type.into(),
            pages_needing_ocr: metadata.pages_needing_ocr,
            has_encoding_issues: metadata.has_encoding_issues,
        }
    }
}

/// A conversion's Markdown, plus what the format observed about the source
/// document.
#[napi(object)]
pub struct Conversion {
    /// The GitHub-Flavored Markdown.
    pub markdown: String,
    /// What the PDF pipeline observed, and `null` for every other format,
    /// which observes none of it.
    pub pdf: Option<PdfMetadata>,
}

impl From<anydoc::Conversion> for Conversion {
    fn from(conversion: anydoc::Conversion) -> Self {
        Conversion { markdown: conversion.markdown, pdf: conversion.pdf.map(Into::into) }
    }
}

/// Detect the format from the content itself: the signature and identity each
/// container specification designates (PDF header, RTF open group, OLE stream
/// names, ZIP package mimetype/content types). Plain-text formats (CSV) carry
/// no signature and return `null`; so does anything unrecognized.
#[napi]
pub fn format_from_bytes(bytes: Uint8Array) -> Option<Format> {
    anydoc::Format::from_bytes(&bytes).map(Format::from)
}

/// The format an extension names, with or without a leading dot.
#[napi]
pub fn format_from_extension(extension: String) -> Option<Format> {
    anydoc::Format::from_extension(extension.trim_start_matches('.')).map(Format::from)
}

/// The format a path's extension names.
#[napi]
pub fn format_from_path(path: String) -> Option<Format> {
    anydoc::Format::from_path(std::path::Path::new(&path)).map(Format::from)
}

/// Convert a document file to Markdown. The format is detected from the file
/// content; the extension is the fallback for signature-less formats (CSV)
/// and unrecognizable containers.
///
/// Rejects with an `Error` carrying a `ConvertErrorCode` on `code`; a file
/// that cannot be read is `'io'`.
#[napi(ts_return_type = "Promise<string>")]
pub fn to_markdown(path: String) -> AsyncTask<MarkdownFileTask> {
    AsyncTask::new(MarkdownFileTask { path, failure: Failure::default() })
}

/// Convert an in-memory document to Markdown. Without a format, it is
/// detected from the content, which signature-less formats (CSV) have to name
/// explicitly.
///
/// Rejects with an `Error` carrying a `ConvertErrorCode` on `code`.
#[napi(ts_return_type = "Promise<string>")]
pub fn to_markdown_bytes(
    bytes: Uint8Array,
    format: Option<Format>,
) -> AsyncTask<MarkdownBytesTask> {
    AsyncTask::new(MarkdownBytesTask {
        bytes: bytes.to_vec(),
        format: format.map(Into::into),
        failure: Failure::default(),
    })
}

/// Convert an in-memory document to Markdown, keeping what the conversion
/// observed about the source document. Same conversion as `toMarkdownBytes`,
/// same single pass over the bytes; it reports what the Markdown alone
/// cannot carry.
///
/// Only PDFs observe anything (`pdf`): page count, whether the document is
/// text-based or scanned, which pages needed OCR and so are absent from the
/// Markdown, and whether broken font encodings may have garbled it. Every
/// other format reports `null`.
///
/// Rejects with an `Error` carrying a `ConvertErrorCode` on `code`.
#[napi(ts_return_type = "Promise<Conversion>")]
pub fn to_markdown_bytes_with_metadata(
    bytes: Uint8Array,
    format: Option<Format>,
) -> AsyncTask<ConversionTask> {
    AsyncTask::new(ConversionTask {
        bytes: bytes.to_vec(),
        format: format.map(Into::into),
        failure: Failure::default(),
    })
}

/// Parse an in-memory document into the document model, which also carries
/// the embedded assets. Without a format, it is detected from the content.
///
/// Unsupported for `pdf`: PDF conversion produces Markdown directly and has
/// no document-model form; use `toMarkdownBytes`.
///
/// Rejects with an `Error` carrying a `ConvertErrorCode` on `code`.
#[napi(ts_return_type = "Promise<Document>")]
pub fn to_document(bytes: Uint8Array, format: Option<Format>) -> AsyncTask<DocumentTask> {
    AsyncTask::new(DocumentTask {
        bytes: bytes.to_vec(),
        format: format.map(Into::into),
        failure: Failure::default(),
    })
}

/// The kind of a failed conversion, held between the two threads a rejection
/// crosses: `compute` runs on the libuv pool, where there is no `Env` to build
/// a JS error with, and `reject` runs on the JS thread, where there is.
#[derive(Default)]
struct Failure(Option<&'static str>);

impl Failure {
    /// Keep the kind, and hand napi the message to reject with.
    fn capture(&mut self, error: anydoc::ConvertError) -> Error {
        self.0 = Some(error.code());
        Error::from_reason(error.to_string())
    }

    /// Rebuild the rejection as an error whose `code` is the `ConvertError`
    /// kind. napi fills `code` from the error's status, so the status here is
    /// a plain string rather than the `Status` enum it defaults to. Anything
    /// that did not come from `capture` is napi's own failure: pass it on.
    fn reject(&self, env: Env, error: Error) -> Error {
        let Some(code) = self.0 else {
            return error;
        };
        let coded = Error::new(code.to_owned(), error.reason.clone());
        Error::from(JsError::from(coded).into_unknown(env))
    }
}

pub struct MarkdownFileTask {
    path: String,
    failure: Failure,
}

impl Task for MarkdownFileTask {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> Result<Self::Output> {
        anydoc::to_markdown(&self.path).map_err(|e| self.failure.capture(e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }

    fn reject(&mut self, env: Env, error: Error) -> Result<Self::JsValue> {
        Err(self.failure.reject(env, error))
    }
}

pub struct MarkdownBytesTask {
    bytes: Vec<u8>,
    format: Option<anydoc::Format>,
    failure: Failure,
}

impl Task for MarkdownBytesTask {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> Result<Self::Output> {
        anydoc::to_markdown_bytes(&self.bytes, self.format).map_err(|e| self.failure.capture(e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }

    fn reject(&mut self, env: Env, error: Error) -> Result<Self::JsValue> {
        Err(self.failure.reject(env, error))
    }
}

pub struct ConversionTask {
    bytes: Vec<u8>,
    format: Option<anydoc::Format>,
    failure: Failure,
}

impl Task for ConversionTask {
    type Output = anydoc::Conversion;
    type JsValue = Conversion;

    fn compute(&mut self) -> Result<Self::Output> {
        anydoc::to_markdown_bytes_with_metadata(&self.bytes, self.format)
            .map_err(|e| self.failure.capture(e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output.into())
    }

    fn reject(&mut self, env: Env, error: Error) -> Result<Self::JsValue> {
        Err(self.failure.reject(env, error))
    }
}

pub struct DocumentTask {
    bytes: Vec<u8>,
    format: Option<anydoc::Format>,
    failure: Failure,
}

impl Task for DocumentTask {
    type Output = anydoc::model::Document;
    type JsValue = Document;

    fn compute(&mut self) -> Result<Self::Output> {
        anydoc::to_document(&self.bytes, self.format).map_err(|e| self.failure.capture(e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output.into())
    }

    fn reject(&mut self, env: Env, error: Error) -> Result<Self::JsValue> {
        Err(self.failure.reject(env, error))
    }
}
