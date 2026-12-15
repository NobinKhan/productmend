//! Deterministic HTML/SEO/GEO extractor — rubric Stage 1 (docs/CRO_GEO_RUBRIC.md).
//!
//! Zero LLM tokens: every signal here is computed from the raw HTML with
//! `scraper`. JSON-LD blocks are read from the *original* HTML first; the
//! page is then stripped of `<script>`, `<style>`, `<noscript>`, and HTML
//! comments before any text-based extraction (prompt-injection hardening).

use scraper::{ElementRef, Html, Selector};

use crate::domain::audit::{ExtractedPage, OfferSchemaFlags, ProductSchemaFlags};

/// Maximum characters of description text passed to the LLM.
const DESCRIPTION_CAP: usize = 4_000;
/// Paragraphs shorter than this are ignored as description candidates.
const MIN_PARAGRAPH_LEN: usize = 40;
/// How many of the longest paragraphs make up the extracted description.
const DESCRIPTION_PARAGRAPH_COUNT: usize = 3;

/// Extracts every deterministic signal from a fetched (or pasted) page.
pub fn extract(html: &str, final_url: &str) -> ExtractedPage {
    let raw = Html::parse_document(html);

    // JSON-LD must come from the raw document (it lives in <script> blocks).
    let jsonld_nodes = collect_jsonld_types(&raw);

    // Security: strip active/metadata content and comments before text work.
    let sanitized = sanitize_html(html);
    let doc = Html::parse_document(&sanitized);

    let title = meta_text(&doc, "title");
    let meta_description = meta_attr(&doc, "name", "description");
    let canonical_url = first_attr(&doc, "link[rel='canonical']", "href");
    let og_title = meta_attr(&doc, "property", "og:title");
    let og_image = meta_attr(&doc, "property", "og:image");
    let og_price_amount = meta_attr(&doc, "property", "og:price:amount")
        .or_else(|| meta_attr(&doc, "property", "product:price:amount"));
    let og_price_currency = meta_attr(&doc, "property", "og:price:currency")
        .or_else(|| meta_attr(&doc, "property", "product:price:currency"));

    let h1s = heading_texts(&doc, "h1");
    let h2s = heading_texts(&doc, "h2");
    let h3s = heading_texts(&doc, "h3");

    let visible = visible_text(&doc);
    let (price, currency) = detect_price(&doc, &jsonld_nodes, &og_price_amount, &og_price_currency);

    // Content images only: scope to <main> when the page has one, and skip
    // client-side template srcs (Shopify-style "#[...]" / "{{...}}").
    let imgs = content_images(&doc);
    let img_count = imgs.len();
    let imgs_missing_alt = imgs
        .iter()
        .filter(|img| {
            img.attr("alt")
                .map(|alt| alt.trim().is_empty())
                .unwrap_or(true)
        })
        .count();
    let primary_img = find_primary_image(&imgs, og_image.as_deref());
    let hero_lazy_loading = primary_img
        .map(|img| {
            img.attr("loading")
                .map(|loading| loading.eq_ignore_ascii_case("lazy"))
                .unwrap_or(false)
        })
        .unwrap_or(false);
    // og:image is the store's own hero choice — trust it when the DOM has no
    // usable match (many stores render galleries client-side).
    // The store's own og:image wins when present: it is the hero the merchant
    // chose, and galleries are often rendered client-side.
    let primary_image_url = og_image
        .clone()
        .filter(|src| is_usable_image_src(src))
        .or_else(|| {
            primary_img
                .map(|img| {
                    img.attr("src")
                        .or_else(|| img.attr("data-src"))
                        .unwrap_or_default()
                        .to_string()
                })
                .filter(|src| is_usable_image_src(src))
        });

    // JSON-LD coverage flags.
    let product_nodes: Vec<&serde_json::Value> = jsonld_nodes
        .iter()
        .filter(|node| jsonld_is_type(node, "Product"))
        .collect();
    let product_schema = product_schema_flags(&product_nodes);
    let offer_schema = offer_schema_flags(&jsonld_nodes);
    let has_aggregate_rating_schema = jsonld_nodes
        .iter()
        .any(|node| jsonld_is_type(node, "AggregateRating"));
    let has_review_schema = jsonld_nodes
        .iter()
        .any(|node| jsonld_is_type(node, "Review"));
    let has_faq_schema = jsonld_nodes
        .iter()
        .any(|node| jsonld_is_type(node, "FAQPage"));

    let cta_text = detect_cta(&doc);

    ExtractedPage {
        url: final_url.to_string(),
        canonical_url,
        title,
        h1s,
        h2s,
        h3s,
        meta_description,
        og_title,
        og_image,
        og_price_amount,
        price,
        currency,
        primary_image_url,
        hero_lazy_loading,
        img_count,
        imgs_missing_alt,
        description_text: extract_description(&doc),
        word_count: visible.split_whitespace().count(),
        has_viewport: meta_attr(&doc, "name", "viewport").is_some(),
        product_schema,
        offer_schema,
        has_aggregate_rating_schema,
        has_review_schema,
        has_faq_schema,
        cta_text,
        shipping_microcopy: visible.contains("shipping") || visible.contains("delivery"),
        returns_microcopy: contains_any(
            &visible,
            &[
                "return policy",
                "returns within",
                "money-back",
                "money back",
                "easy return",
                "30-day return",
                "free return",
            ],
        ),
        warranty_microcopy: visible.contains("warranty")
            || visible.contains("guaranteed")
            || visible.contains("guarantee"),
        has_faq_section: headings_match(&doc, &["faq", "frequently asked"]),
        has_reviews_section: headings_match(&doc, &["review", "rating", "what customers say"])
            || visible.contains("customer review"),
    }
}

// ---------------------------------------------------------------------------
// Sanitization
// ---------------------------------------------------------------------------

/// Removes `<script>`, `<style>`, `<noscript>` elements (including their
/// contents) and HTML comments via a small state machine. Case-insensitive.
/// All slicing happens at ASCII tag delimiters, which never occur inside
/// multi-byte UTF-8 sequences, so the output decodes losslessly.
fn sanitize_html(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out: Vec<u8> = Vec::with_capacity(html.len());
    let mut rest: &[u8] = html.as_bytes();
    let mut rest_lower: &[u8] = lower.as_bytes();

    const STRIPPED: [(&str, &[u8]); 3] = [
        ("<script", b"</script>"),
        ("<style", b"</style>"),
        ("<noscript", b"</noscript>"),
    ];

    while !rest.is_empty() {
        if rest_lower.starts_with(b"<!--") {
            match find_subsequence(rest_lower, b"-->") {
                Some(end) => {
                    rest = &rest[end + 3..];
                    rest_lower = &rest_lower[end + 3..];
                }
                None => break,
            }
            continue;
        }
        let Some((_, close)) = STRIPPED
            .iter()
            .find(|(open, _)| rest_lower.starts_with(open.as_bytes()))
        else {
            let copy_len = next_tag_boundary(rest_lower);
            out.extend_from_slice(&rest[..copy_len]);
            rest = &rest[copy_len..];
            rest_lower = &rest_lower[copy_len..];
            continue;
        };
        match find_subsequence(rest_lower, close) {
            Some(end) => {
                rest = &rest[end + close.len()..];
                rest_lower = &rest_lower[end + close.len()..];
            }
            None => break, // Unterminated element: drop the rest.
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Length until the next byte that could start a stripped construct
/// (`<`, the only opener we care about). At least 1 so we always progress.
fn next_tag_boundary(rest: &[u8]) -> usize {
    match rest[1..].iter().position(|b| *b == b'<') {
        Some(position) => position + 1,
        None => rest.len(),
    }
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

// ---------------------------------------------------------------------------
// JSON-LD
// ---------------------------------------------------------------------------

/// Collects every node from all `application/ld+json` blocks, flattening
/// top-level arrays and `@graph` members.
fn collect_jsonld_types(doc: &Html) -> Vec<serde_json::Value> {
    let mut nodes = Vec::new();
    let Ok(selector) = Selector::parse("script[type='application/ld+json']") else {
        return nodes;
    };
    for element in doc.select(&selector) {
        let text: String = element.text().collect::<Vec<_>>().join("");
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue; // Malformed JSON-LD is a deterministic miss, not an error.
        };
        flatten_jsonld(&value, &mut nodes);
    }
    nodes
}

fn flatten_jsonld(value: &serde_json::Value, out: &mut Vec<serde_json::Value>) {
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                flatten_jsonld(item, out);
            }
        }
        object => {
            out.push(object.clone());
            if let Some(graph) = object.get("@graph") {
                flatten_jsonld(graph, out);
            }
        }
    }
}

fn jsonld_is_type(node: &serde_json::Value, type_name: &str) -> bool {
    match node.get("@type") {
        Some(serde_json::Value::String(actual)) => actual == type_name,
        Some(serde_json::Value::Array(types)) => {
            types.iter().any(|t| t.as_str() == Some(type_name))
        }
        _ => false,
    }
}

fn product_schema_flags(product_nodes: &[&serde_json::Value]) -> ProductSchemaFlags {
    let Some(product) = product_nodes.first() else {
        return ProductSchemaFlags::default();
    };
    let has_value = |field: &str| product.get(field).map(|v| !v.is_null()).unwrap_or(false);
    ProductSchemaFlags {
        present: true,
        name: has_value("name"),
        image: has_value("image"),
        description: has_value("description"),
        brand: has_value("brand"),
        sku: has_value("sku"),
    }
}

/// Offer coverage — either a top-level `Offer` node or `offers` nested
/// inside a `Product` (the common Shopify @graph shape).
fn offer_schema_flags(all_nodes: &[serde_json::Value]) -> OfferSchemaFlags {
    let nested: Vec<&serde_json::Value> = all_nodes
        .iter()
        .filter(|node| jsonld_is_type(node, "Product"))
        .filter_map(|product| product.get("offers"))
        .collect();
    let top_level: Vec<&serde_json::Value> = all_nodes
        .iter()
        .filter(|node| jsonld_is_type(node, "Offer"))
        .collect();
    let Some(offer) = top_level.first().or_else(|| nested.first()) else {
        return OfferSchemaFlags::default();
    };
    // offers may itself be an array or an AggregateOffer wrapper.
    let offer = match offer {
        serde_json::Value::Array(items) => items.first().unwrap_or(offer),
        other => other,
    };
    let has_value = |field: &str| offer.get(field).map(|v| !v.is_null()).unwrap_or(false);
    OfferSchemaFlags {
        present: true,
        price: has_value("price") || offer.get("lowPrice").map(|v| !v.is_null()).unwrap_or(false),
        price_currency: has_value("priceCurrency"),
        availability: has_value("availability"),
    }
}

// ---------------------------------------------------------------------------
// Text & metadata helpers
// ---------------------------------------------------------------------------

fn selector_or_empty(css: &str) -> Option<Selector> {
    Selector::parse(css).ok()
}

fn select<'a>(doc: &'a Html, css: &str) -> Vec<ElementRef<'a>> {
    match selector_or_empty(css) {
        Some(selector) => doc.select(&selector).collect(),
        None => Vec::new(),
    }
}

/// `<title>` text.
fn meta_text(doc: &Html, tag: &str) -> Option<String> {
    select(doc, tag)
        .first()
        .map(|element| element.text().collect::<String>().trim().to_string())
        .filter(|text| !text.is_empty())
}

/// Meta element content by attribute name/value (e.g. property="og:title").
fn meta_attr(doc: &Html, attr: &str, value: &str) -> Option<String> {
    let css = format!("meta[{attr}='{value}']");
    select(doc, &css)
        .first()
        .and_then(|element| element.attr("content"))
        .map(|content| content.trim().to_string())
        .filter(|content| !content.is_empty())
}

fn first_attr(doc: &Html, css: &str, attr: &str) -> Option<String> {
    select(doc, css)
        .first()
        .and_then(|element| element.attr(attr))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn heading_texts(doc: &Html, tag: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for element in select(doc, tag) {
        let text = element
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if text.is_empty() {
            continue;
        }
        // A heading this long is polluted by hidden menus/option lists (a real
        // storefront pattern), so it cannot name the product.
        if text.chars().count() > 140 {
            continue;
        }
        if seen.iter().any(|existing| existing == &text) {
            continue;
        }
        seen.push(text);
        if seen.len() >= 20 {
            break;
        }
    }
    seen
}

/// True when a src can be shown without client-side templating.
fn is_usable_image_src(src: &str) -> bool {
    (src.starts_with("http://") || src.starts_with("https://"))
        && !src.contains("#[")
        && !src.contains("{{")
        && !src.contains("${")
}

/// Images that belong to the page content (not nav/footer chrome).
fn content_images(doc: &Html) -> Vec<ElementRef<'_>> {
    let has_main = !select(doc, "main").is_empty();
    let css = if has_main { "main img" } else { "img" };
    select(doc, css)
        .into_iter()
        .filter(|img| {
            let src = img
                .attr("src")
                .or_else(|| img.attr("data-src"))
                .unwrap_or_default();
            // Tracking pixels and spacers are not product content.
            let tiny = img
                .attr("width")
                .and_then(|w| w.parse::<u32>().ok())
                .map(|w| w <= 2)
                .unwrap_or(false)
                || img
                    .attr("height")
                    .and_then(|h| h.parse::<u32>().ok())
                    .map(|h| h <= 2)
                    .unwrap_or(false);
            if tiny || src.contains("pixel") || src.contains("analytics") {
                return false;
            }
            is_usable_image_src(src)
                || img
                    .attr("data-src")
                    .map(is_usable_image_src)
                    .unwrap_or(false)
                || img.attr("srcset").is_some()
        })
        .collect()
}

fn headings_match(doc: &Html, needles: &[&str]) -> bool {
    for tag in ["h1", "h2", "h3", "h4"] {
        for heading in heading_texts(doc, tag) {
            let lower = heading.to_ascii_lowercase();
            if needles.iter().any(|needle| lower.contains(needle)) {
                return true;
            }
        }
    }
    false
}

/// All visible text of the sanitized body.
fn visible_text(doc: &Html) -> String {
    select(doc, "body")
        .first()
        .map(|body| body.text().collect::<Vec<_>>().join(" "))
        .unwrap_or_default()
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    let lower = haystack.to_ascii_lowercase();
    needles.iter().any(|needle| lower.contains(needle))
}

// ---------------------------------------------------------------------------
// Product signals
// ---------------------------------------------------------------------------

/// Deterministic price detection: og:price → JSON-LD Offer → meta itemprop →
/// first currency-prefixed amount in visible text.
fn detect_price(
    doc: &Html,
    jsonld_nodes: &[serde_json::Value],
    og_price_amount: &Option<String>,
    og_price_currency: &Option<String>,
) -> (Option<String>, Option<String>) {
    if let Some(amount) = og_price_amount {
        return (
            Some(amount.trim().to_string()),
            og_price_currency.clone().map(|c| c.trim().to_string()),
        );
    }
    // JSON-LD Offer — top-level, nested inside Product.offers, or wrapped in
    // AggregateOffer (the common Shopify @graph shapes).
    let offer = jsonld_nodes
        .iter()
        .find(|node| jsonld_is_type(node, "Offer"))
        .or_else(|| {
            jsonld_nodes
                .iter()
                .filter(|node| jsonld_is_type(node, "Product"))
                .find_map(|product| product.get("offers"))
        })
        .map(|offer| match offer {
            serde_json::Value::Array(items) => items.first().unwrap_or(offer),
            other => other,
        })
        .and_then(|offer| {
            let price = offer
                .get("price")
                .and_then(|p| p.as_str())
                .or_else(|| offer.get("lowPrice").and_then(|p| p.as_str()))
                .map(str::to_string);
            let currency = offer
                .get("priceCurrency")
                .and_then(|c| c.as_str())
                .map(str::to_string);
            price.map(|p| (p, currency))
        });
    if let Some((price, currency)) = offer {
        return (Some(price), currency);
    }
    if let Some(price) = first_attr(doc, "meta[itemprop='price']", "content") {
        return (
            Some(price),
            first_attr(doc, "meta[itemprop='currency']", "content"),
        );
    }

    // Visible-text scan: currency symbol (or trailing ISO code) followed by a
    // plausible amount.
    let visible = visible_text(doc);
    if let Some((amount, currency)) = scan_for_price(&visible) {
        return (Some(amount), Some(currency));
    }
    (None, None)
}

fn scan_for_price(text: &str) -> Option<(String, String)> {
    const SYMBOLS: [(&str, &str); 7] = [
        ("$", "USD"),
        ("€", "EUR"),
        ("£", "GBP"),
        ("¥", "JPY"),
        ("₹", "INR"),
        ("৳", "BDT"),
        ("A$", "AUD"),
    ];
    for (symbol, code) in SYMBOLS {
        if let Some(index) = text.find(symbol) {
            let tail = &text[index + symbol.len()..].trim_start();
            let digits: String = tail
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
                .collect();
            let digits = digits.trim_end_matches(&[',', '.'][..]);
            if digits.chars().any(|c| c.is_ascii_digit()) && !digits.is_empty() {
                return Some((digits.to_string(), code.to_string()));
            }
        }
    }
    None
}

/// Finds the primary product image: og:image match first, then the first
/// `<img>` whose src is a public URL and does not look like UI chrome.
fn find_primary_image<'a>(
    imgs: &[ElementRef<'a>],
    og_image: Option<&str>,
) -> Option<ElementRef<'a>> {
    // 1) The exact og:image element.
    if let Some(og) = og_image {
        if let Some(found) = imgs
            .iter()
            .copied()
            .find(|img| img.attr("src").map(|src| src == og).unwrap_or(false))
        {
            return Some(found);
        }
    }

    // 2) First content image that is not chrome.
    imgs.iter().copied().find(|img| !is_chrome_image(img))
}

fn is_chrome_image(img: &ElementRef<'_>) -> bool {
    let src = img
        .attr("src")
        .or_else(|| img.attr("data-src"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    [
        "logo",
        "icon",
        "sprite",
        "pixel",
        "badge",
        "placeholder",
        "nav_lite",
        "avatar",
    ]
    .iter()
    .any(|needle| src.contains(needle))
}

/// Detects the primary CTA button/link text.
fn detect_cta(doc: &Html) -> Option<String> {
    const CTA_PATTERNS: [&str; 8] = [
        "add to cart",
        "add to bag",
        "buy now",
        "checkout",
        "order now",
        "purchase",
        "pre-order",
        "subscribe",
    ];
    // Real storefronts frequently render the buy button client-side and leave
    // only a label attribute on a custom element (e.g. Shopify's
    // `<add-to-cart data-label-add-to-cart="ADD TO CART">`), so attributes are
    // scanned alongside visible text.
    let mut candidates: Vec<String> = Vec::new();
    for element in select(
        doc,
        "a, button, input, [aria-label], [data-label-add-to-cart], add-to-cart, buy-now",
    ) {
        let label = element
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for attr in [
            "value",
            "aria-label",
            "data-label-add-to-cart",
            "data-label-preorder",
        ] {
            if let Some(value) = element.attr(attr) {
                candidates.push(value.trim().to_string());
            }
        }
        if !label.is_empty() {
            candidates.push(label);
        }
    }
    for pattern in CTA_PATTERNS {
        if let Some(candidate) = candidates
            .iter()
            .find(|candidate| candidate.to_ascii_lowercase().contains(pattern))
        {
            return Some(candidate.trim().to_string());
        }
    }
    None
}

/// Description heuristic: the longest paragraphs on the page (top 3,
/// re-joined in document order), capped at 4,000 characters for the LLM.
fn extract_description(doc: &Html) -> String {
    let mut paragraphs: Vec<(usize, String)> = select(doc, "p")
        .iter()
        .map(|p| {
            p.text()
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|text| text.len() >= MIN_PARAGRAPH_LEN)
        .enumerate()
        .collect();
    if paragraphs.is_empty() {
        return String::new();
    }
    // Variant selectors and carousels repeat the same copy; keep it once.
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    paragraphs.retain(|(_, text)| seen.insert(text.clone()));
    paragraphs.sort_by_key(|(_, text)| std::cmp::Reverse(text.len()));
    paragraphs.truncate(DESCRIPTION_PARAGRAPH_COUNT);
    paragraphs.sort_by_key(|(index, _)| *index);
    let description = paragraphs
        .into_iter()
        .map(|(_, text)| text)
        .collect::<Vec<_>>()
        .join("\n\n");
    if description.len() > DESCRIPTION_CAP {
        // Cap at a word boundary near the limit.
        let cut = description
            .char_indices()
            .map(|(i, _)| i)
            .take_while(|i| *i <= DESCRIPTION_CAP)
            .last()
            .unwrap_or(DESCRIPTION_CAP);
        description[..cut].to_string()
    } else {
        description
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dev helper: run the extractor against a real saved page.
    /// `EXTRACT_FIXTURE=/tmp/page.html EXTRACT_URL=https://store/p cargo test
    /// extract_fixture -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn extract_fixture() {
        let path = std::env::var("EXTRACT_FIXTURE").expect("EXTRACT_FIXTURE not set");
        let url =
            std::env::var("EXTRACT_URL").unwrap_or_else(|_| "https://example.test/p".to_string());
        let html = std::fs::read_to_string(&path).expect("fixture unreadable");
        let page = extract(&html, &url);
        println!(
            "{}",
            serde_json::to_string_pretty(&page).expect("serializes")
        );
    }

    const SAMPLE_PAGE: &str = r#"
<!DOCTYPE html>
<html>
<head>
  <title>Aurora Desk Lamp — Supplier Copy</title>
  <meta name="description" content="Desk lamp. LED. Good for lighting.">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta property="og:title" content="Aurora Desk Lamp">
  <meta property="og:image" content="https://cdn.example.com/aurora-lamp.jpg">
  <meta property="og:price:amount" content="49.99">
  <meta property="og:price:currency" content="USD">
  <link rel="canonical" href="https://store.example.com/products/aurora-lamp">
  <script type="application/ld+json">
  {"@context":"https://schema.org","@type":"Product","name":"Aurora Desk Lamp",
   "offers":{"@type":"Offer","price":"49.99","priceCurrency":"USD",
   "availability":"https://schema.org/InStock"}}
  </script>
  <style>body { color: red; }</style>
  <script>alert("never visible to extraction");</script>
</head>
<body>
  <h1>Aurora Desk Lamp</h1>
  <img src="https://cdn.example.com/aurora-lamp.jpg" alt="Aurora desk lamp on a nightstand">
  <img src="https://cdn.example.com/icon-sprite.png">
  <p>This is a desk lamp that provides lighting for your desk while you work on your desk
     tasks for many hours of the day and evening.</p>
  <button>Add to Cart</button>
  <!-- an HTML comment that must vanish -->
</body>
</html>"#;

    #[test]
    fn sanitizes_scripts_styles_noscript_and_comments() {
        let sanitized = sanitize_html(
            "<p>keep</p><script>evil()</script><style>.x{}</style>\
             <noscript>ns</noscript><!-- gone --><b>also keep</b>",
        );
        assert!(
            !sanitized.contains("evil()"),
            "script content must be stripped"
        );
        assert!(
            !sanitized.contains(".x{}"),
            "style content must be stripped"
        );
        assert!(
            !sanitized.contains("ns"),
            "noscript content must be stripped"
        );
        assert!(!sanitized.contains("gone"), "comments must be stripped");
        assert!(sanitized.contains("keep"));
    }

    #[test]
    fn sanitization_is_case_insensitive_and_handles_unterminated_tags() {
        let sanitized = sanitize_html("<p>a</p><SCRIPT>bad()</SCRIPT><style>never closed");
        assert!(!sanitized.contains("bad()"));
        assert!(sanitized.contains("<p>a</p>"));
        assert!(!sanitize_html("<p>x</p><script>forever").contains("forever"));
    }

    #[test]
    fn extracts_core_product_signals() {
        let page = extract(
            SAMPLE_PAGE,
            "https://store.example.com/products/aurora-lamp",
        );

        assert_eq!(
            page.title.as_deref(),
            Some("Aurora Desk Lamp — Supplier Copy")
        );
        assert_eq!(page.h1s, vec!["Aurora Desk Lamp".to_string()]);
        assert_eq!(
            page.canonical_url.as_deref(),
            Some("https://store.example.com/products/aurora-lamp")
        );
        assert_eq!(page.price.as_deref(), Some("49.99"));
        assert_eq!(page.currency.as_deref(), Some("USD"));
        assert_eq!(
            page.primary_image_url.as_deref(),
            Some("https://cdn.example.com/aurora-lamp.jpg")
        );
        assert_eq!(page.cta_text.as_deref(), Some("Add to Cart"));
        assert!(page.has_viewport);
        assert!(
            !page.hero_lazy_loading,
            "hero image is not lazy-loaded here"
        );
    }

    #[test]
    fn detects_schema_coverage() {
        let page = extract(
            SAMPLE_PAGE,
            "https://store.example.com/products/aurora-lamp",
        );
        assert!(page.product_schema.present);
        assert!(page.product_schema.name);
        assert!(!page.product_schema.image, "Product node lacks image");
        assert!(!page.product_schema.brand);
        assert!(!page.product_schema.sku);
        assert!(page.offer_schema.present);
        assert!(page.offer_schema.price);
        assert!(page.offer_schema.price_currency);
        assert!(page.offer_schema.availability);
        assert!(!page.has_faq_schema, "no FAQPage schema in sample");
        assert!(!page.has_aggregate_rating_schema);
    }

    #[test]
    fn counts_images_and_missing_alt() {
        let page = extract(
            SAMPLE_PAGE,
            "https://store.example.com/products/aurora-lamp",
        );
        assert_eq!(page.img_count, 2);
        assert_eq!(page.imgs_missing_alt, 1, "the sprite has no alt text");
    }

    #[test]
    fn strips_scripts_from_visible_text_and_description() {
        let page = extract(
            SAMPLE_PAGE,
            "https://store.example.com/products/aurora-lamp",
        );
        assert!(page.description_text.contains("desk lamp"));
        assert!(!page.description_text.contains("alert"));
        assert!(page.word_count > 10);
    }

    #[test]
    fn drops_polluted_h1_skips_templated_images_and_reads_attribute_cta() {
        // Real storefront shapes: an h1 polluted by a hidden edition menu,
        // client-side templated image srcs, and a custom-element buy button.
        let html = r#"
        <html><body><main>
          <h1>Camera Edition Carryology Essentials Edition Google Edition Heritage Edition
              INNOVERA Edition Premium Edition Previous Edition Second Edition Single Rail
              System Third Edition Gaming Edition FutureGrain Edition Clay Owl Edition New</h1>
          <img src="https://cdn.example.com/#[sku.currency]/#[sku.code]/0" alt="">
          <img src="https://cdn.example.com/hero.jpg" alt="Hero shot">
          <add-to-cart data-label-add-to-cart="ADD TO CART"></add-to-cart>
          <p>This wallet hides an extra section for bills and cards, and it does so without
             adding bulk to your pocket.</p>
        </main></body></html>"#;
        let page = extract(html, "https://example.com/p");
        assert!(page.h1s.is_empty(), "polluted h1 must not name the product");
        assert_eq!(page.img_count, 1, "templated srcs are not content images");
        assert_eq!(
            page.primary_image_url.as_deref(),
            Some("https://cdn.example.com/hero.jpg")
        );
        assert_eq!(page.cta_text.as_deref(), Some("ADD TO CART"));
    }

    #[test]
    fn falls_back_to_og_image_when_gallery_is_client_side() {
        let html = r#"
        <html><head>
          <meta property="og:image" content="https://cdn.example.com/og-hero.jpg">
        </head><body><main>
          <img src="https://cdn.example.com/#[sku.currency]/#[sku.code]/0">
        </main></body></html>"#;
        let page = extract(html, "https://example.com/p");
        assert_eq!(
            page.primary_image_url.as_deref(),
            Some("https://cdn.example.com/og-hero.jpg")
        );
    }

    #[test]
    fn deduplicates_repeated_description_paragraphs() {
        let paragraph = "A slim all-rounder with classic good looks and clever hidden storage for \
                         bills, cards and coins without adding bulk to your pocket.";
        let html =
            format!("<html><body><main><p>{paragraph}</p><p>{paragraph}</p></main></body></html>");
        let page = extract(&html, "https://example.com/p");
        assert_eq!(page.description_text.matches("slim all-rounder").count(), 1);
    }

    #[test]
    fn price_falls_back_to_visible_text_symbols() {
        let html = r#"
        <html><body>
          <h1>Widget</h1>
          <p>This is a very fine widget with many features that you will enjoy using daily.</p>
          <span>Now only $1,299.00</span>
        </body></html>"#;
        let page = extract(html, "https://example.com/widget");
        assert_eq!(page.price.as_deref(), Some("1,299.00"));
        assert_eq!(page.currency.as_deref(), Some("USD"));
    }
}
