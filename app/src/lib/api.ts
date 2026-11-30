// Typed wrappers around the Tauri commands (see src-tauri/src/commands.rs).
// Tauri maps camelCase argument names to the snake_case Rust parameters.

import { invoke } from "@tauri-apps/api/core";
import { i18n } from "./i18n.svelte";
import type {
  SearchSite,
  AppError,
  AppStatus,
  Authority,
  Broker,
  CaseDetail,
  CaseSummary,
  CatalogInfo,
  CategoryView,
  Channel,
  ComplaintReason,
  CreateResult,
  Dashboard,
  DraftItem,
  Evidence,
  Finding,
  Letter,
  MailConfig,
  MailSettings,
  Notices,
  Outcome,
  Profile,
  ReplyClass,
  Request,
  SearchView,
  SendResult,
  Status,
  SyncedReply,
  TickReport,
} from "./types";

/** Localised texts for native file dialogs (title and file-type filter name). */
export interface DialogText {
  title: string;
  filter: string;
}

export const api = {
  appStatus: () => invoke<AppStatus>("app_status"),
  initApp: () => invoke<void>("init_app"),
  retryOpen: () => invoke<void>("retry_open"),

  listProfiles: () => invoke<Profile[]>("list_profiles"),
  saveProfile: (profile: Profile) => invoke<Profile>("save_profile", { profile }),
  deleteProfile: (id: string) => invoke<void>("delete_profile", { id }),

  listBrokers: () => invoke<Broker[]>("list_brokers", { lang: i18n.locale }),
  listCategories: () => invoke<CategoryView[]>("list_categories", { lang: i18n.locale }),
  listAuthorities: () => invoke<Authority[]>("list_authorities"),
  catalogInfo: () => invoke<CatalogInfo>("catalog_info"),
  updateCatalog: () => invoke<string | null>("update_catalog"),

  getMailConfig: () => invoke<MailSettings>("get_mail_config"),
  setMailConfig: (config: MailConfig, password: string | null, imapPassword: string | null) =>
    invoke<void>("set_mail_config", { config, password, imapPassword }),
  testSmtp: (config: MailConfig, password: string | null) => invoke<void>("test_smtp", { config, password }),

  createRequests: (profileId: string, brokerIds: string[], options: { with_access: boolean; access_only: boolean; objection_reasons?: string | null }) =>
    invoke<CreateResult>("create_requests", { profileId, brokerIds, options }),
  getDashboard: (profileId: string | null) => invoke<Dashboard>("get_dashboard", { profileId, lang: i18n.locale }),
  setOutcome: (id: string, outcome: Outcome) => invoke<Request>("set_outcome", { id, outcome }),
  getRecheckMonths: () => invoke<number>("get_recheck_months"),
  setRecheckMonths: (months: number) => invoke<void>("set_recheck_months", { months }),
  searchSites: () => invoke<SearchSite[]>("search_sites"),
  setSearchOptIn: (brokerId: string, on: boolean) => invoke<void>("set_search_opt_in", { brokerId, on }),
  listCases: (profileId: string | null) => invoke<CaseSummary[]>("list_cases", { profileId, lang: i18n.locale }),
  getCase: (id: string) => invoke<CaseDetail>("get_case", { id, lang: i18n.locale }),
  getRequest: (id: string) => invoke<Request>("get_request", { id }),
  sendableDrafts: () => invoke<DraftItem[]>("sendable_drafts"),
  sendRequest: (id: string) => invoke<Request>("send_request", { id }),
  sendRequests: (ids: string[]) => invoke<SendResult[]>("send_requests", { ids }),
  exportEml: (id: string) => invoke<string>("export_eml", { id }),
  markSentManually: (id: string, channel: Channel, date: string | null, note: string | null) =>
    invoke<Request>("mark_sent_manually", { id, channel, date, note }),
  setStatus: (id: string, status: Status, note: string | null) => invoke<Request>("set_status", { id, status, note }),
  recordExtension: (id: string, until: string) => invoke<Request>("record_extension", { id, until }),
  draftReminder: (id: string) => invoke<Request>("draft_reminder", { id }),
  draftIdentityReply: (id: string) => invoke<Request>("draft_identity_reply", { id }),
  draftComplaint: (id: string, reason: ComplaintReason) => invoke<Request>("draft_complaint", { id, reason }),
  markComplaintFiled: (complaintId: string, date: string | null) =>
    invoke<Request>("mark_complaint_filed", { complaintId, date }),
  escalate: (id: string, to: string) => invoke<Request>("escalate", { id, to }),
  recordFinding: (profileId: string, brokerId: string, url: string) =>
    invoke<Finding>("record_finding", { profileId, brokerId, url }),
  runSearch: (profileId: string, brokerId: string) => invoke<SearchView>("run_search", { profileId, brokerId }),

  tickNow: () => invoke<TickReport>("tick_now"),
  getNotices: () => invoke<Notices>("get_notices"),
  ackNotices: () => invoke<Notices>("ack_notices"),

  exportDossier: (id: string) => invoke<string>("export_dossier", { id }),
  attachFile: (id: string, kind: "screenshot" | "attachment" | "letter_receipt", dialog: DialogText) =>
    invoke<Evidence | null>("attach_file", { id, kind, dialog }),
  addReplyManually: (id: string, dialog: DialogText) => invoke<ReplyClass | null>("add_reply_manually", { id, dialog }),
  syncReplies: () => invoke<SyncedReply[]>("sync_replies"),
  mandateText: (profileId: string, brokerId: string, withAccess: boolean, validUntil: string) =>
    invoke<Letter>("mandate_text", { profileId, brokerId, withAccess, validUntil }),
  saveTextFile: (fileName: string, content: string, dialog: DialogText) =>
    invoke<string | null>("save_text_file", { fileName, content, dialog }),

  openFormAssistant: (
    url: string,
    title: string | null,
    leave: { question: string; here: string; browser: string; cancel: string },
  ) => invoke<void>("open_form_assistant", { args: { url, title, leave } }),
  closeFormAssistant: () => invoke<void>("close_form_assistant"),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
  openDataDir: () => invoke<void>("open_data_dir"),
  revealEvidence: (requestId: string, evidenceId: string) => invoke<void>("reveal_evidence", { requestId, evidenceId }),
  discardDraft: (id: string) => invoke<void>("discard_draft", { id }),
};

/** Is this a structured error from a Tauri command (see `AppError` in commands.rs)? */
export function isAppError(e: unknown): e is AppError {
  return typeof e === "object" && e !== null && "message" in e && "kind" in e && "args" in e;
}

/** The English message of any rejection (Tauri error object, Error or string). */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (isAppError(e)) return e.message;
  if (e instanceof Error) return e.message;
  return String(e);
}
