// Mirrors of the serde types from four04me-core and the app commands.

export type Status =
  | "draft"
  | "sent"
  | "query"
  | "completed"
  | "rejected"
  | "overdue"
  | "reminded"
  | "complaint_drafted"
  | "complaint_filed"
  | "escalated"
  | "refound";

export type Channel = "smtp" | "draft" | "letter" | "web_form" | "portal";

export type RequestKind =
  | "bundle"
  | "access"
  | "reminder"
  | "identity_reply"
  | "complaint"
  | "mandate"
  | "leak_access"
  | "leak_damages";

export type ReplyClass = "confirmed" | "no_data" | "identity_query" | "extension" | "rejected" | "auto_reply" | "unknown";

/** `breach`: only for a leak case whose leak is confirmed. */
export type ComplaintReason = "no_response" | "rejected" | "obstruction" | "refound" | "breach";

export interface Agent {
  name: string;
  address: string;
  email: string;
}

export interface Profile {
  id: string;
  full_name: string;
  address: string;
  previous_addresses: string[];
  emails: string[];
  phones: string[];
  birthdate: string | null;
  country: string;
  region: string | null;
  /** Preferred language of the person: one of de, en, fr, es, it, ru, bg, tr. */
  language: string;
  /**
   * Language of the letters. `null` = automatic: the language of the country
   * where the broker is established. Otherwise one of the eight languages.
   */
  letter_language?: string | null;
  agent: Agent | null;
}

export interface Request {
  id: string;
  reference: string;
  profile_id: string;
  broker_id: string;
  kind: RequestKind;
  channel: Channel;
  status: Status;
  subject: string;
  body: string;
  recipient: string | null;
  created_at: string;
  sent_at: string | null;
  message_id: string | null;
  deadline_at: string | null;
  extended_until: string | null;
  parent_id: string | null;
  status_changed_at: string;
}

export interface CaseSummary {
  case: Request;
  broker_name: string;
  next_step: string;
  due: string | null;
}

export interface Contacts {
  privacy_email: string | null;
  dpo_email: string | null;
  postal: string | null;
  web_form: string | null;
}

export interface Broker {
  id: string;
  name: string;
  jurisdiction: string;
  categories: string[];
  eu_establishment: boolean;
  art27_representative: string | null;
  contacts: Contacts;
  source: { url: string; retrieved: string };
  identity: { matching_fields: string[]; known_id_demand: boolean };
  search: { url_template: string; robots_ok: boolean | null } | null;
  behaviour: { known_tactics: string[]; avg_response_days: number | null };
  supervisory_authority: string | null;
  notes: string | null;
  last_verified: string;
  channel: "smtp" | "web_form" | "letter";
  channel_address: string | null;
  category_labels: string[];
  stale: boolean;
}

export interface CategoryView {
  id: string;
  label: string;
}

export interface Authority {
  id: string;
  country: string;
  region: string | null;
  scope: string;
  name: string;
  short_name: string;
  postal: string | null;
  email: string | null;
  website: string | null;
  complaint_url: string | null;
  source: string | null;
}

export interface CatalogInfo {
  version: string;
  brokers: number;
  authorities: number;
}

export type Security = "tls" | "starttls";

export interface MailConfig {
  from_name: string;
  from_email: string;
  smtp_host: string;
  smtp_port: number;
  smtp_security: Security;
  username: string;
  imap_host: string | null;
  imap_port: number;
  max_per_hour: number;
}

export interface MailSettings {
  config: MailConfig | null;
  has_password: boolean;
  has_imap_password: boolean;
}

export interface Event {
  id: number;
  request_id: string;
  at: string;
  kind: string;
  payload: Record<string, unknown>;
}

export interface Evidence {
  id: string;
  request_id: string;
  kind: string;
  path: string;
  sha256: string;
  at: string;
}

export interface Finding {
  id: string;
  profile_id: string;
  broker_id: string;
  at: string;
  url: string;
  snippet_hash: string;
  after_request_id: string | null;
}

export interface CaseDetail {
  case: Request;
  next_step: string;
  due: string | null;
  children: Request[];
  events: Event[];
  evidence: Evidence[];
  findings: Finding[];
  broker: Broker | null;
  profile: Profile | null;
  authority: Authority | null;
  mail_configured: boolean;
  transitions: Status[];
  /** [request id, letter language] of letters whose template has no legal review yet. */
  unreviewed: [string, string][];
  /** [request id, letter language] of every letter, for the `lang` attribute. */
  languages: [string, string][];
}

export interface AppStatus {
  initialized: boolean;
  db_exists: boolean;
  data_dir: string | null;
  open_error: string | null;
  has_profiles: boolean;
  mail_configured: boolean;
  catalog_version: string | null;
  version: string;
  stage: string;
}

export interface Notices {
  overdue: string[];
  reminders: string[];
  complaints: string[];
  authority_silent: string[];
  recheck: string[];
  last_tick: string | null;
  last_error: string | null;
}

export interface TickReport {
  overdue: string[];
  reminders_drafted: string[];
  complaints_drafted: string[];
  authority_silent: string[];
  recheck_due: string[];
}

export interface CreateResult {
  created: Request[];
  skipped: { broker_id: string; broker_name: string; reason: string; code: string | null; args: string[] }[];
}

export interface DraftItem {
  id: string;
  reference: string;
  kind: RequestKind;
  broker_name: string;
  recipient: string;
}

export interface SendResult {
  id: string;
  reference: string | null;
  ok: boolean;
  error: AppError | null;
}

/**
 * An error from a Tauri command (M2.4). `code` is the key `errors.<code>`,
 * `kind` the error kind for the prefix, `args` fill {a}, {b}, {c};
 * `message` is the English text used when there is no translation.
 */
export interface AppError {
  code: string | null;
  kind: string;
  args: string[];
  message: string;
}

export interface SyncedReply {
  reference: string;
  broker_id: string;
  from: string;
  subject: string;
  suggestion: ReplyClass;
}

export type SearchView =
  | { outcome: "found"; url: string }
  | { outcome: "not_found"; url: string }
  | { outcome: "not_allowed"; reason: string }
  | { outcome: "blocked"; url: string; status: number };

export interface Letter {
  subject: string;
  body: string;
}

// ------------------------------------------------------------------ dashboard

export type ListingState = "unknown" | "listed" | "in_progress" | "removed" | "not_listed" | "listed_again" | "stuck";
export type Outcome = "deleted" | "no_data";

export interface StateSource {
  /** "finding" | "reply" | "user" | "status" | "none" */
  kind: string;
  at: string | null;
  url: string | null;
}

export interface BrokerRow {
  profile_id: string;
  broker_id: string;
  broker_name: string;
  country: string;
  case_id: string | null;
  reference: string | null;
  status: Status | null;
  state: ListingState;
  state_label: string;
  since: string | null;
  source: StateSource;
  next_step: string | null;
  due: string | null;
  recheck_at: string | null;
  contacted: boolean;
}

export interface HistoryPoint {
  week: string;
  counts: [ListingState, number][];
}

/** Where a broker stands in the removal process (status heatmap). */
export type Phase = "found" | "requested" | "answered" | "stuck" | "done" | "refound";

/** One broker's path through the weeks of `Dashboard.history`. */
export interface BrokerTrack {
  profile_id: string;
  broker_id: string;
  broker_name: string;
  category: string;
  case_id: string | null;
  phases: (Phase | null)[];
  sent_at: string | null;
  replied_at: string | null;
  done_at: string | null;
}

export interface FeedItem {
  at: string;
  profile_id: string;
  broker_id: string;
  broker_name: string;
  reference: string;
  case_id: string;
  text: string;
}

export interface Totals {
  counts: [ListingState, number][];
  contacted: number;
  done: number;
  attention: number;
  progress: number | null;
}

export interface Dashboard {
  generated_at: string;
  profile_id: string | null;
  totals: Totals;
  brokers: BrokerRow[];
  history: HistoryPoint[];
  tracks: BrokerTrack[];
  feed: FeedItem[];
  recheck_months: number;
}

/** A site the search module knows (M1.11). */
export interface SearchSite {
  broker_id: string;
  name: string;
  /** Cleared by the catalog maintainers: on by default. */
  cleared: boolean;
  /** Switched on by the user for a site that is not cleared. */
  opted_in: boolean;
}

// ------------------------------------------------------------------ data leaks

/** State of the downloaded leak list (Have I Been Pwned, CC BY 4.0). */
export interface BreachListInfo {
  /** When the list was downloaded; null = not yet. */
  fetched_at: string | null;
  count: number;
  /** Consent given and an HIBP key stored. */
  hibp_ready: boolean;
  attribution: string;
  license_url: string;
}

export type LeakSource = "hibp_account" | "domain" | "mailbox" | "hpi" | "uni_bonn" | "hibp_notify" | "hibp_web" | "xon";
export type LeakState = "open" | "done" | "dismissed";

export interface Leak {
  id: string;
  profile_id: string;
  /** HIBP name of the leak. */
  breach: string;
  source: LeakSource;
  /** The address (HIBP) or domain that linked it. */
  matched: string;
  found_at: string;
  /** The person's data were in the leak (HIBP found the address, or the company confirmed it). */
  confirmed: boolean;
  state: LeakState;
  steps_done: string[];
  case_id: string | null;
}

/** Whom to write to about a leak (from the company's privacy notice). */
export interface Controller {
  name: string;
  email: string | null;
  postal: string | null;
  /** ISO 3166-1 alpha-2. */
  country: string | null;
}

export interface StepView {
  key: string;
  group: "protect" | "rights";
  /** Translated by the core. */
  title: string;
  help: string;
  done: boolean;
}

export interface LeakView {
  leak: Leak;
  title: string;
  domain: string;
  breach_date: string | null;
  pwn_count: number;
  /** HIBP's description, English plain text. */
  description: string;
  /** What leaked, translated by the core. */
  data_classes: string[];
  /** unverified, fabricated, sensitive, retired, spam_list, malware, stealer_log */
  flags: string[];
  url: string;
  steps: StepView[];
  controller: Controller | null;
  can_write: boolean;
  case: CaseSummary | null;
  can_claim_damages: boolean;
  can_complain: boolean;
  /** Not in the downloaded list. */
  unknown: boolean;
  attribution: string;
}

export interface LeakCheck {
  found: Leak[];
  known: number;
  unknown_breaches: string[];
  /** Leaks a free search named that are not in the HIBP list (no company to write to). */
  unmatched?: string[];
}

/** Free search services that answer by mail. */
export type MailService = "hpi" | "uni_bonn" | "hibp_notify";

export interface ServiceEntry {
  /** The service as the result names it, e.g. "dropbox.com" or "Unknown (Exploit.in Compilation)". */
  name: string;
  domain?: string;
  /** Free text, as the service wrote it (e.g. "Okt. 2016"). */
  date?: string;
  verified?: boolean;
  /** HIBP data class names ("Passwords", …). */
  data: string[];
  /** Matching leak in the HIBP list. */
  breach?: string;
}

export interface ServiceReport {
  service: MailService;
  email: string;
  received_at: string;
  found: boolean;
  entries: ServiceEntry[];
  /** The mail provider confirmed the sender (DKIM/SPF/DMARC). */
  sender_verified: boolean;
  /** The mail's layout was recognised (HPI); otherwise known leak names were picked out. */
  layout_known: boolean;
}

export interface LeakSearchStatus {
  reports: ServiceReport[];
  /** [service, ISO time] the person last opened the service's page. */
  opened: [MailService, string][];
  xon_ready: boolean;
  /** IMAP is set up, so result mails can be picked up. */
  can_pick_up: boolean;
}

export interface ServicePickup {
  reports: ServiceReport[];
  check: LeakCheck;
}

export interface ImportCandidate {
  breach: string;
  title: string;
  domain: string;
  breach_date: string | null;
}
