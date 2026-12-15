//! Audit domain models: deterministic extraction facts, the strict
//! LLM `AuditReport` schema (see docs/CRO_GEO_RUBRIC.md), and API DTOs.

use serde::{Deserialize, Serialize};

/// How the audited page content was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceMode {
    Url,
    HtmlPaste,
}

// ---------------------------------------------------------------------------
// Stage 1 — deterministic extractor output (pure Rust `scraper`, 0 LLM tokens)
// ---------------------------------------------------------------------------

/// Structured-data coverage flags for `schema.org/Product`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProductSchemaFlags {
    pub present: bool,
    pub name: bool,
    pub image: bool,
    pub description: bool,
    pub brand: bool,
    pub sku: bool,
}

/// Structured-data coverage flags for `schema.org/Offer`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfferSchemaFlags {
    pub present: bool,
    pub price: bool,
    pub price_currency: bool,
    pub availability: bool,
}

/// Every deterministic signal the extractor computes from the page.
/// Serialized compactly (~1.5–3 KB) and passed to the LLM inside
/// `<untrusted_page_data>` delimiters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedPage {
    /// Final URL after redirects (or the user-supplied URL for pasted HTML).
    pub url: String,
    pub canonical_url: Option<String>,
    pub title: Option<String>,
    pub h1s: Vec<String>,
    pub h2s: Vec<String>,
    pub h3s: Vec<String>,
    pub meta_description: Option<String>,
    pub og_title: Option<String>,
    pub og_image: Option<String>,
    pub og_price_amount: Option<String>,
    pub price: Option<String>,
    pub currency: Option<String>,
    pub primary_image_url: Option<String>,
    /// Whether the primary hero image uses `loading="lazy"` (LCP penalty).
    pub hero_lazy_loading: bool,
    pub img_count: usize,
    pub imgs_missing_alt: usize,
    /// Visible product description text, capped at 4,000 chars for the LLM.
    pub description_text: String,
    pub word_count: usize,
    pub has_viewport: bool,
    pub product_schema: ProductSchemaFlags,
    pub offer_schema: OfferSchemaFlags,
    pub has_aggregate_rating_schema: bool,
    pub has_review_schema: bool,
    pub has_faq_schema: bool,
    /// Text of the detected primary CTA, if any.
    pub cta_text: Option<String>,
    pub shipping_microcopy: bool,
    pub returns_microcopy: bool,
    pub warranty_microcopy: bool,
    pub has_faq_section: bool,
    pub has_reviews_section: bool,
}

// ---------------------------------------------------------------------------
// Stage 2 — strict LLM output (Fireworks structured JSON, validated via serde)
// ---------------------------------------------------------------------------

/// 0–100 numeric scores per rubric dimension.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scores {
    pub overall: u8,
    pub cro: u8,
    pub seo: u8,
    pub geo: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeakSeverity {
    Critical,
    High,
    Medium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeakCategory {
    Cro,
    Seo,
    Geo,
    Trust,
}

/// One revenue leak with exact evidence from the page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevenueLeak {
    pub severity: LeakSeverity,
    pub category: LeakCategory,
    pub title: String,
    /// Exact quote or measured fact from the page.
    pub evidence: String,
    /// Concrete impact on shopper conversion or AI visibility.
    pub why_it_hurts: String,
    /// Exact change to make.
    pub fix_action: String,
}

/// A buyer-objection FAQ with an answer-ready (1–3 sentence) response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Faq {
    pub question: String,
    pub answer: String,
}

/// The "After" product page copy — rendered ONLY through typed SolidJS v2
/// components. Never injected as raw HTML.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewritePayload {
    /// Benefit-led product title.
    pub headline: String,
    /// One-sentence value proposition.
    pub subheadline: String,
    /// 4–5 scannable benefit-first bullets.
    pub benefit_bullets: Vec<String>,
    /// 2 concise persuasive paragraphs.
    pub description_paragraphs: Vec<String>,
    /// 3 concrete reassurance badges (Shipping, Returns, Warranty).
    pub trust_strip: Vec<String>,
    /// Action-oriented primary button text.
    pub cta_label: String,
    pub faqs: Vec<Faq>,
}

/// Copy-paste SEO / AI-search (GEO) kit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeoGeoKit {
    /// ≤ 60 chars keyword + benefit title.
    pub meta_title: String,
    /// ≤ 155 chars compelling meta description.
    pub meta_description: String,
    /// Validated `schema.org/Product` JSON-LD.
    pub product_json_ld: serde_json::Value,
    /// Validated `schema.org/FAQPage` JSON-LD.
    pub faq_json_ld: serde_json::Value,
}

/// The complete validated LLM audit output (docs/CRO_GEO_RUBRIC.md §Stage 2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub scores: Scores,
    /// 2-sentence plain-English diagnosis of the biggest revenue leak.
    pub summary: String,
    pub revenue_leaks: Vec<RevenueLeak>,
    pub rewritten_page: RewritePayload,
    pub seo_geo_kit: SeoGeoKit,
}

impl AuditReport {
    /// Deterministic post-parse validation beyond serde's shape checks.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("overall", self.scores.overall),
            ("cro", self.scores.cro),
            ("seo", self.scores.seo),
            ("geo", self.scores.geo),
        ] {
            if value > 100 {
                return Err(format!("Score '{name}' out of range 0–100: {value}"));
            }
        }
        if self.rewritten_page.benefit_bullets.is_empty() {
            return Err("rewritten_page.benefit_bullets must not be empty".to_string());
        }
        if self.rewritten_page.description_paragraphs.is_empty() {
            return Err("rewritten_page.description_paragraphs must not be empty".to_string());
        }
        if self
            .seo_geo_kit
            .product_json_ld
            .get("@type")
            .and_then(|t| t.as_str())
            != Some("Product")
        {
            return Err("seo_geo_kit.product_json_ld must have \"@type\": \"Product\"".to_string());
        }
        if self
            .seo_geo_kit
            .faq_json_ld
            .get("@type")
            .and_then(|t| t.as_str())
            != Some("FAQPage")
        {
            return Err("seo_geo_kit.faq_json_ld must have \"@type\": \"FAQPage\"".to_string());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// API DTOs
// ---------------------------------------------------------------------------

/// Complete audit payload returned to clients (also the sanitized projection
/// served at `GET /api/v1/public/reports/:token` — contains no workspace or
/// user identifiers).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditResponse {
    pub id: String,
    pub created_at: String,
    pub target_url: String,
    pub source_mode: SourceMode,
    pub scores: Scores,
    pub summary: String,
    pub revenue_leaks: Vec<RevenueLeak>,
    pub rewritten_page: RewritePayload,
    pub seo_geo_kit: SeoGeoKit,
    pub extracted: ExtractedPage,
    pub model_used: String,
    pub latency_ms: i64,
    /// Ephemeral (anonymous) or workspace share token, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_token: Option<String>,
}

/// Compact row for the workspace audit history list (no heavy JSON blobs).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditSummary {
    pub id: String,
    pub target_url: String,
    pub source_mode: SourceMode,
    pub scores: Scores,
    pub created_at: String,
}

/// Live SSE progress step labels streamed during an audit run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditStep {
    FetchingPage,
    CheckingSeoGeo,
    FindingConversionLeaks,
    RewritingProductPage,
}

/// One SSE progress event payload.
#[derive(Debug, Clone, Serialize)]
pub struct AuditStepEvent {
    pub step: AuditStep,
    pub message: String,
}
