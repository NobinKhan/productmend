import type { ExtractedPage, RewritePayload, SeoGeoKit } from "../../types/api";
import { CopyBlock } from "../ui/CopyBlock";
import { Tabs } from "../ui/Tabs";

export interface ExportTabsProps {
  rewritten: RewritePayload;
  kit: SeoGeoKit;
  extracted: ExtractedPage;
}

/** Escapes text for safe inclusion in generated HTML (copy-only string). */
function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

/** Builds the ready-to-paste HTML/Tailwind product section (copy-only). */
function buildSectionHtml(rewritten: RewritePayload, extracted: ExtractedPage): string {
  const bullets = rewritten.benefit_bullets
    .map((bullet) => `      <li>${escapeHtml(bullet)}</li>`)
    .join("\n");
  const trust = rewritten.trust_strip
    .map((item) => `    <span>${escapeHtml(item)}</span>`)
    .join("\n");
  const paragraphs = rewritten.description_paragraphs
    .map((paragraph) => `  <p>${escapeHtml(paragraph)}</p>`)
    .join("\n");
  const faqs = rewritten.faqs
    .map(
      (faq) =>
        `  <details>\n    <summary>${escapeHtml(faq.question)}</summary>\n    <p>${escapeHtml(faq.answer)}</p>\n  </details>`,
    )
    .join("\n");
  const image = extracted.primary_image_url
    ? `  <img src="${escapeHtml(extracted.primary_image_url)}" alt="${escapeHtml(rewritten.headline)}" width="800" height="800" loading="eager" />\n`
    : "";
  const price =
    extracted.price !== null
      ? `  <p class="price">${escapeHtml(extracted.currency ?? "")} ${escapeHtml(extracted.price)}</p>\n`
      : "";

  return `<section class="productmend-section" aria-label="${escapeHtml(rewritten.headline)}">
${image}  <h1>${escapeHtml(rewritten.headline)}</h1>
  <p class="subheadline">${escapeHtml(rewritten.subheadline)}</p>
${price}  <div class="trust-strip">
${trust}
  </div>
  <button type="button" class="cta">${escapeHtml(rewritten.cta_label)}</button>
  <ul class="benefits">
${bullets}
  </ul>
${paragraphs}
  <div class="faqs">
${faqs}
  </div>
</section>`;
}

function prettyJson(value: unknown): string {
  return JSON.stringify(value, null, 2);
}

export function ExportTabs(props: ExportTabsProps) {
  const copyTab = () => (
    <div class="space-y-3">
      <CopyBlock label="Headline" value={props.rewritten.headline} maxHeightClass="max-h-24" />
      <CopyBlock label="Subheadline" value={props.rewritten.subheadline} maxHeightClass="max-h-24" />
      <CopyBlock
        label="Benefit bullets"
        value={props.rewritten.benefit_bullets.map((bullet) => `• ${bullet}`).join("\n")}
      />
      <CopyBlock
        label="Description"
        value={props.rewritten.description_paragraphs.join("\n\n")}
      />
      <CopyBlock
        label="FAQs"
        value={props.rewritten.faqs
          .map((faq) => `Q: ${faq.question}\nA: ${faq.answer}`)
          .join("\n\n")}
      />
      <CopyBlock label="Trust strip" value={props.rewritten.trust_strip.join("\n")} maxHeightClass="max-h-32" />
      <CopyBlock label="CTA label" value={props.rewritten.cta_label} maxHeightClass="max-h-20" />
    </div>
  );

  const htmlTab = () => (
    <div class="space-y-3">
      <p class="text-[13px] leading-relaxed text-ink-secondary">
        Paste this section into your product template. Classes are plain semantic hooks — style
        them with your theme, or copy the values from the After preview.
      </p>
      <CopyBlock
        label="Product section HTML"
        value={buildSectionHtml(props.rewritten, props.extracted)}
        maxHeightClass="max-h-[28rem]"
      />
    </div>
  );

  const jsonLdTab = () => (
    <div class="space-y-3">
      <CopyBlock label="Meta title" value={props.kit.meta_title} maxHeightClass="max-h-20" />
      <CopyBlock label="Meta description" value={props.kit.meta_description} maxHeightClass="max-h-24" />
      <CopyBlock
        label="Product JSON-LD (schema.org/Product)"
        value={prettyJson(props.kit.product_json_ld)}
        maxHeightClass="max-h-[22rem]"
      />
      <CopyBlock
        label="FAQ JSON-LD (schema.org/FAQPage)"
        value={prettyJson(props.kit.faq_json_ld)}
        maxHeightClass="max-h-[22rem]"
      />
    </div>
  );

  return (
    <Tabs
      label="Export kit"
      items={[
        { value: "copy", label: "Copy", content: copyTab() },
        { value: "html", label: "HTML section", content: htmlTab() },
        { value: "jsonld", label: "JSON-LD", content: jsonLdTab() },
      ]}
    />
  );
}
