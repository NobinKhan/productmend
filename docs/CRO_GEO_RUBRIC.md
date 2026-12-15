# CRO, SEO & AI-Search (GEO) Evaluation Rubric

ProductMend uses a **two-stage evaluation pipeline** so technical scores are 100% deterministic (zero hallucination) while copy/CRO rewrites leverage fast Fireworks open-weight models.

## Stage 1: Deterministic Extractor (Pure Rust `scraper` — 0 LLM Tokens)
Extract and compute these exact signals from the fetched HTML (or pasted HTML):
1. **Product Identity:** `<title>`, `<h1>`, meta description, canonical URL, OpenGraph `og:title`/`og:image`/`og:price:amount`, primary product image URL, detected price + currency.
2. **Heading & Content Structure:** H1 count (flag 0 or >1), H2/H3 list, visible product description text (capped at 4,000 chars for LLM), word count.
3. **Image SEO:** Total product/content `<img>` count, count missing non-empty `alt` text, whether primary hero image uses `loading="lazy"` (LCP penalty).
4. **Structured Data (SEO + GEO):** Parse all `<script type="application/ld+json">` blocks and check for:
   - `schema.org/Product` (`name`, `image`, `description`, `brand`, `sku`)
   - `Offer` (`price`, `priceCurrency`, `availability`)
   - `AggregateRating` / `Review`
   - `FAQPage` schema (critical for AI-search citations)
5. **Conversion Signals:** Primary CTA button presence (`Add to Cart`, `Buy Now`, `Checkout`), proximity of shipping/returns/warranty microcopy, presence of FAQ/reviews/trust signals, viewport meta tag.

## Stage 2: Fireworks Open-Weight LLM Analysis & Rewrite (Strict JSON Schema)
Pass ONLY the compact `ExtractedPage` JSON (~1.5–3 KB) inside `<untrusted_page_data>` tags to a fast Fireworks open-weight model (e.g., DeepSeek V3 / Qwen / Llama open-weight available on Fireworks—verify active model ID via live Fireworks docs).

### Required JSON Output Structure (`AuditReport`)
```json
{
  "scores": {
    "overall": 0,
    "cro": 0,
    "seo": 0,
    "geo": 0
  },
  "summary": "2-sentence plain-English diagnosis of the biggest revenue leak.",
  "revenue_leaks": [
    {
      "severity": "critical | high | medium",
      "category": "cro | seo | geo | trust",
      "title": "Short issue headline",
      "evidence": "Exact quote or measured fact from the page",
      "why_it_hurts": "Concrete impact on shopper conversion or AI visibility",
      "fix_action": "Exact change to make"
    }
  ],
  "rewritten_page": {
    "headline": "Benefit-led product title (clear, specific, no hype fluff)",
    "subheadline": "1-sentence value proposition answering who it is for and why it wins",
    "benefit_bullets": ["4 to 5 scannable benefit-first bullets (not raw supplier specs)"],
    "description_paragraphs": ["2 concise persuasive paragraphs"],
    "trust_strip": ["3 concrete reassurance badges e.g. Shipping, Returns, Warranty"],
    "cta_label": "Action-oriented primary button text",
    "faqs": [
      { "question": "Real buyer objection?", "answer": "Direct, specific answer." }
    ]
  },
  "seo_geo_kit": {
    "meta_title": "<= 60 chars keyword + benefit title",
    "meta_description": "<= 155 chars compelling meta description",
    "product_json_ld": { "@context": "https://schema.org", "@type": "Product" },
    "faq_json_ld": { "@context": "https://schema.org", "@type": "FAQPage" }
  }
}
```

### Prompt Quality Rules
- Never invent fake discounts, fake review counts, or fake brand awards not present on the page.
- If shipping/return details are missing on the original page, flag it as a conversion leak and use clean editable placeholders (e.g., `[Insert your shipping window, e.g., 2–4 business days]`) in the trust strip.
- Write `faqs` to be **answer-ready** (concise, factual 1–3 sentence answers) so AI engines (ChatGPT, Perplexity, Google AI) can directly quote them.
