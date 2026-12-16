// SPDX-License-Identifier: Apache-2.0

//! CapStudio ingestion crate:
//! - Pure-Rust Evidence Wall PDF inspection (`hayro-syntax`)
//! - Zero-Chromium Paste-a-Link OpenGraph/HTML metadata extraction with SSRF guard
//! - Oklab Brand-Kit palette generation & WCAG 2.x contrast verification
//! - Stock B-Roll query sanitization, Zero-GPL license verification, and 1-tap magnetic planning

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod brand_kit;
pub mod error;
pub mod link_metadata;
pub mod pdf_evidence;
pub mod stock_broll;

pub use brand_kit::{
    BrandKitPalette, SrgbColor, WcagLevel, generate_accessible_brand_kit, relative_luminance,
    verify_wcag_contrast, wcag_contrast_ratio,
};
pub use error::{IngestError, IngestResult};
pub use link_metadata::{LinkMetadata, extract_html_link_metadata, validate_public_http_url};
pub use pdf_evidence::{PdfEvidenceSummary, PdfPageGeometry, inspect_pdf_evidence};
pub use stock_broll::{
    MagneticBrollPlanner, MagneticPlacement, SanitizedStockQuery, SnapBoundary, SnapBoundaryKind,
    StockClipMetadata, StockProvider, StockQueryRequest, TimelineInterval, is_zero_gpl_license,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_valid_pdf_bytes() -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n");
        let off1 = out.len();
        out.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
        let off2 = out.len();
        out.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");
        let off3 = out.len();
        out.extend_from_slice(
            b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>\nendobj\n",
        );
        let xref_offset = out.len();
        out.extend_from_slice(b"xref\n0 4\n0000000000 65535 f \n");
        out.extend_from_slice(format!("{off1:010} 00000 n \n").as_bytes());
        out.extend_from_slice(format!("{off2:010} 00000 n \n").as_bytes());
        out.extend_from_slice(format!("{off3:010} 00000 n \n").as_bytes());
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
            )
            .as_bytes(),
        );
        out
    }

    #[test]
    fn hayro_inspects_valid_evidence_pdf_and_rejects_corrupt_bytes() {
        let summary = inspect_pdf_evidence(minimal_valid_pdf_bytes()).expect("parse minimal PDF");
        assert_eq!(summary.page_count, 1);
        assert!((summary.pages[0].width_pt - 612.0).abs() < 1e-2);
        assert!((summary.pages[0].height_pt - 792.0).abs() < 1e-2);

        let err = inspect_pdf_evidence(b"not a pdf file at all".to_vec());
        assert!(matches!(err, Err(IngestError::InvalidPdf(_))));
    }

    #[test]
    fn paste_a_link_extracts_opengraph_metadata_and_blocks_ssrf_urls() {
        let html = r##"<!doctype html>
        <html>
          <head>
            <title>Fallback Title</title>
            <meta property="og:title" content="CapStudio &amp; AI Video" />
            <meta property="og:description" content="Local-first 6-platform studio." />
            <meta property="og:site_name" content="CapStudio" />
            <meta property="og:image" content="/assets/hero.png" />
            <meta name="theme-color" content="#6366F1" />
            <link rel="canonical" href="https://example.org/capstudio" />
          </head>
        </html>"##;

        let meta = extract_html_link_metadata("https://example.org/blog/post", html)
            .expect("extract metadata");
        assert_eq!(meta.canonical_url, "https://example.org/capstudio");
        assert_eq!(meta.title.as_deref(), Some("CapStudio & AI Video"));
        assert_eq!(
            meta.description.as_deref(),
            Some("Local-first 6-platform studio.")
        );
        assert_eq!(
            meta.image_url.as_deref(),
            Some("https://example.org/assets/hero.png")
        );
        assert_eq!(meta.theme_color.as_deref(), Some("#6366F1"));

        for blocked in [
            "http://127.0.0.1:8080/secret",
            "http://localhost/admin",
            "http://169.254.169.254/latest/meta-data",
            "file:///etc/passwd",
        ] {
            assert!(matches!(
                validate_public_http_url(blocked),
                Err(IngestError::UnsafeUrl { .. })
            ));
        }
    }

    #[test]
    fn oklab_brand_kit_guarantees_wcag_aa_and_guard_rejects_low_contrast() {
        let dark_kit = generate_accessible_brand_kit("#6366F1", true).expect("dark brand kit");
        assert!(dark_kit.surface_contrast >= 4.5);
        assert!(dark_kit.accent_contrast >= 4.5);

        let light_kit = generate_accessible_brand_kit("#E11D48", false).expect("light brand kit");
        assert!(light_kit.surface_contrast >= 4.5);
        assert!(light_kit.accent_contrast >= 4.5);

        let light_gray = SrgbColor::from_hex("#CCCCCC").expect("hex");
        let white = SrgbColor::from_hex("#FFFFFF").expect("hex");
        assert!(matches!(
            verify_wcag_contrast(light_gray, white, WcagLevel::AaNormal),
            Err(IngestError::InsufficientContrast { .. })
        ));
    }
}
