/**
 * SINGLE SOURCE OF TRUTH for frontend API types — mirrors
 * `backend/src/domain/audit.rs` and `backend/src/domain/tenant.rs` 1-to-1.
 * Never redeclare these shapes elsewhere.
 */

export type SourceMode = "url" | "html_paste";

export type AuditStep =
  | "fetching_page"
  | "checking_seo_geo"
  | "finding_conversion_leaks"
  | "rewriting_product_page";

export interface AuditStepEvent {
  step: AuditStep;
  message: string;
}

export interface Scores {
  overall: number;
  cro: number;
  seo: number;
  geo: number;
}

export type LeakSeverity = "critical" | "high" | "medium";
export type LeakCategory = "cro" | "seo" | "geo" | "trust";

export interface RevenueLeak {
  severity: LeakSeverity;
  category: LeakCategory;
  title: string;
  evidence: string;
  why_it_hurts: string;
  fix_action: string;
}

export interface Faq {
  question: string;
  answer: string;
}

export interface RewritePayload {
  headline: string;
  subheadline: string;
  benefit_bullets: string[];
  description_paragraphs: string[];
  trust_strip: string[];
  cta_label: string;
  faqs: Faq[];
}

export interface SeoGeoKit {
  meta_title: string;
  meta_description: string;
  product_json_ld: Record<string, unknown>;
  faq_json_ld: Record<string, unknown>;
}

export interface ProductSchemaFlags {
  present: boolean;
  name: boolean;
  image: boolean;
  description: boolean;
  brand: boolean;
  sku: boolean;
}

export interface OfferSchemaFlags {
  present: boolean;
  price: boolean;
  price_currency: boolean;
  availability: boolean;
}

export interface ExtractedPage {
  url: string;
  canonical_url: string | null;
  title: string | null;
  h1s: string[];
  h2s: string[];
  h3s: string[];
  meta_description: string | null;
  og_title: string | null;
  og_image: string | null;
  og_price_amount: string | null;
  price: string | null;
  currency: string | null;
  primary_image_url: string | null;
  hero_lazy_loading: boolean;
  img_count: number;
  imgs_missing_alt: number;
  description_text: string;
  word_count: number;
  has_viewport: boolean;
  product_schema: ProductSchemaFlags;
  offer_schema: OfferSchemaFlags;
  has_aggregate_rating_schema: boolean;
  has_review_schema: boolean;
  has_faq_schema: boolean;
  cta_text: string | null;
  shipping_microcopy: boolean;
  returns_microcopy: boolean;
  warranty_microcopy: boolean;
  has_faq_section: boolean;
  has_reviews_section: boolean;
}

export interface AuditReport {
  scores: Scores;
  summary: string;
  revenue_leaks: RevenueLeak[];
  rewritten_page: RewritePayload;
  seo_geo_kit: SeoGeoKit;
}

export interface AuditResponse extends AuditReport {
  id: string;
  created_at: string;
  target_url: string;
  source_mode: SourceMode;
  extracted: ExtractedPage;
  model_used: string;
  latency_ms: number;
  public_token?: string;
}

export interface AuditSummary {
  id: string;
  target_url: string;
  source_mode: SourceMode;
  scores: Scores;
  created_at: string;
}

/* ------------------------------- Auth / tenant ------------------------------ */

export type Role = "owner" | "admin" | "member" | "viewer";

export interface UserDto {
  id: string;
  email: string;
  full_name: string;
}

export interface WorkspaceDto {
  id: string;
  name: string;
  slug: string;
  plan: string;
  monthly_audit_limit: number;
  created_at: string;
}

export interface MemberDto {
  user_id: string;
  email: string;
  full_name: string;
  role: Role;
  created_at: string;
}

export interface AuthMeResponse {
  user: UserDto;
  workspaces: WorkspaceDto[];
  active_workspace_id: string;
  role: Role;
}

/* --------------------------------- Requests -------------------------------- */

export interface FreeAuditRequest {
  url: string;
  html?: string;
  turnstile_token: string;
}

export interface AuditRequest {
  url: string;
  html?: string;
}

export interface ApiErrorBody {
  error: { code: string; message: string };
}
