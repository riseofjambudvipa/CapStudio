// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust Evidence Wall PDF document inspection via `hayro-syntax`.

use std::sync::Arc;

use hayro_syntax::Pdf;
use serde::{Deserialize, Serialize};

use crate::error::{IngestError, IngestResult};

/// Page geometry extracted from a PDF for Evidence Wall card layout & callout anchoring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PdfPageGeometry {
    /// Zero-based page index.
    pub page_index: usize,
    /// Rendered page width in PDF points (`1 pt = 1/72 in`).
    pub width_pt: f32,
    /// Rendered page height in PDF points.
    pub height_pt: f32,
}

/// Verified structural summary of an ingested PDF Evidence Wall source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PdfEvidenceSummary {
    /// PDF specification version string (e.g. `"1.4"`, `"1.7"`).
    pub pdf_version: String,
    /// Total number of pages in the PDF.
    pub page_count: usize,
    /// Per-page dimensions in PDF points.
    pub pages: Vec<PdfPageGeometry>,
}

/// Parses raw PDF bytes with pure-Rust `hayro-syntax` and extracts Evidence Wall page geometry.
pub fn inspect_pdf_evidence(bytes: Vec<u8>) -> IngestResult<PdfEvidenceSummary> {
    const MAX_PDF_BYTES: usize = 64 * 1024 * 1024;
    if bytes.len() > MAX_PDF_BYTES {
        return Err(IngestError::InvalidPdf(format!("PDF exceeds 64 MiB cap ({} bytes)", bytes.len())));
    }
    if bytes.len() < 8 {
        return Err(IngestError::InvalidPdf(
            "buffer too short to be a PDF document".to_string(),
        ));
    }

    let pdf = Pdf::new(Arc::new(bytes))
        .map_err(|err| IngestError::InvalidPdf(format!("{err:?}")))?;

    let pdf_version = format!("{:?}", pdf.version());
    let mut pages = Vec::new();

    for (page_index, page) in pdf.pages().iter().enumerate() {
        let (width_pt, height_pt) = page.render_dimensions();
        pages.push(PdfPageGeometry {
            page_index,
            width_pt,
            height_pt,
        });
    }

    if pages.is_empty() {
        return Err(IngestError::InvalidPdf(
            "PDF contains zero renderable pages".to_string(),
        ));
    }

    Ok(PdfEvidenceSummary {
        pdf_version,
        page_count: pages.len(),
        pages,
    })
}
