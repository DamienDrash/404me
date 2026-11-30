// Labels for enum values, date formatting and error translation – all through i18n.

import { i18n, t, has } from "./i18n.svelte";
import type { Channel, ComplaintReason, Event, ReplyClass, RequestKind, Status } from "./types";

export const ALL_STATUSES: Status[] = [
  "draft",
  "sent",
  "query",
  "completed",
  "rejected",
  "overdue",
  "reminded",
  "complaint_drafted",
  "complaint_filed",
  "escalated",
  "refound",
];

/** Statuses that need the user's attention. */
export const ATTENTION: Status[] = ["draft", "query", "overdue", "rejected", "complaint_drafted", "refound"];

export const COMPLAINT_REASONS: ComplaintReason[] = ["no_response", "rejected", "obstruction", "refound"];

/** Look up `<group>.<value>`; unknown values are shown raw rather than as a key. */
function label(group: string, value: string | null | undefined): string {
  if (!value) return "–";
  const key = `${group}.${value}`;
  return has(key) ? t(key) : value;
}

export const statusLabel = (s: Status | string) => label("status", s);
export const channelLabel = (c: Channel | string) => label("channel", c);
export const brokerChannelLabel = (c: string) => label("brokerChannel", c);
export const kindLabel = (k: RequestKind | string) => label("kind", k);
export const listingLabel = (s: string) => label("listing", s);
export const replyLabel = (r: ReplyClass | string) => label("reply", r);
export const reasonLabel = (r: ComplaintReason | string) => label("reason", r);
/** Catalog categories are kebab-case ids ("credit-agency"). */
export const categoryLabel = (c: string) => label("category", c);
/** The next step is derived from the status (the core's text is German only). */
export const nextStepLabel = (s: Status | string) => label("nextStep", s);
export const evidenceKindLabel = (k: string) => label("evidenceKind", k);

// ------------------------------------------------------------------ dates

const fmtCache = new Map<string, Intl.DateTimeFormat>();
function dtf(withTime: boolean): Intl.DateTimeFormat {
  const key = `${i18n.locale}|${withTime}`;
  let f = fmtCache.get(key);
  if (!f) {
    f = new Intl.DateTimeFormat(i18n.locale, {
      day: "2-digit",
      month: "2-digit",
      year: "numeric",
      ...(withTime ? { hour: "2-digit", minute: "2-digit" } : {}),
    });
    fmtCache.set(key, f);
  }
  return f;
}

export function fmtDate(iso: string | null | undefined): string {
  if (!iso) return "–";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? "–" : dtf(false).format(d);
}

export function fmtDateTime(iso: string | null | undefined): string {
  if (!iso) return "–";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? "–" : dtf(true).format(d);
}

/** Today as YYYY-MM-DD in local time (for <input type="date">). */
export function today(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

export function addMonths(iso: string, months: number): string {
  const d = new Date(iso);
  d.setMonth(d.getMonth() + months);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

export function isPast(iso: string | null | undefined): boolean {
  return !!iso && new Date(iso).getTime() < Date.now();
}

/** Compare strings for sorting in the current UI language. */
export function compare(a: string, b: string): number {
  return a.localeCompare(b, i18n.locale);
}

// ------------------------------------------------------------------ timeline

function s(v: unknown): string {
  return typeof v === "string" ? v : v == null ? "" : JSON.stringify(v);
}

/** One line of text for a timeline event. */
export function describeEvent(e: Event): string {
  const p = e.payload ?? {};
  switch (e.kind) {
    case "created":
      return t("event.created", { kind: kindLabel(s(p.kind)), channel: channelLabel(s(p.channel)) });
    case "sent":
      return p.to
        ? t("event.sentTo", { channel: channelLabel(s(p.channel)), to: s(p.to) })
        : t("event.sent", { channel: channelLabel(s(p.channel)) });
    case "status":
      return t("event.status", { from: statusLabel(s(p.from)), to: statusLabel(s(p.to)) });
    case "note":
      return t("event.note", { text: s(p.text) });
    case "extension":
      return p.capped
        ? t("event.extensionCapped", { date: fmtDate(s(p.until)) })
        : t("event.extension", { date: fmtDate(s(p.until)) });
    case "drafted":
      return t("event.drafted", { kind: kindLabel(s(p.kind)), reference: s(p.reference) });
    case "reply":
      return t("event.reply", {
        from: s(p.from),
        subject: s(p.subject),
        suggestion: p.suggestion ? replyLabel(s(p.suggestion)) : t("event.replyUnclassified"),
      });
    case "found":
      return t("event.found", { url: s(p.url) });
    case "authority_silent":
      return t("event.authoritySilent");
    case "outcome":
      return s(p.outcome) === "no_data" ? t("event.outcomeNoData") : t("event.outcomeDeleted");
    case "recheck_due":
      return t("event.recheckDue");
    default:
      return `${e.kind}: ${s(p)}`;
  }
}

// ------------------------------------------------------------------ errors

/** Error prefixes of the core (thiserror) → i18n key. */
const PREFIXES: [string, string][] = [
  ["not allowed: ", "errors.prefix.notAllowed"],
  ["invalid input: ", "errors.prefix.invalid"],
  ["not found: ", "errors.prefix.notFound"],
  ["mail error: ", "errors.prefix.mail"],
  ["network error: ", "errors.prefix.network"],
  ["secret store error: ", "errors.prefix.secret"],
  ["signature check failed: ", "errors.prefix.signature"],
  ["database error: ", "errors.prefix.database"],
  ["I/O error: ", "errors.prefix.io"],
];

/**
 * Known messages (from the core and from src-tauri/src/commands.rs) → i18n key.
 * Capture groups are passed as {a}, {b}, {c}.
 */
const KNOWN: [RegExp, string][] = [
  [/online catalog updates are disabled in this build.*/, "errors.catalogUpdatesDisabled"],
  [/no mail account configured.*/, "errors.noMailAccount"],
  [/no mail password stored.*/, "errors.noMailPassword"],
  [/^no password stored.*/, "errors.noPassword"],
  [/hourly limit of (\d+) mails reached.*/, "errors.hourlyLimit"],
  [/rate limit: at most one search per broker and minute/, "errors.searchRateLimit"],
  [/(\S+) was already sent and stays in the record/, "errors.alreadySentStays"],
  [/(\S+) was already sent/, "errors.alreadySent"],
  [/(\S+) has no email recipient.*/, "errors.noRecipient"],
  [/^no email recipient$/, "errors.noRecipientPlain"],
  [/case (\S+) with this broker is still open \((.+)\).*/, "errors.caseStillOpen"],
  [/case (\S+) was completed; a new request is only allowed after.*/, "errors.caseCompleted"],
  [/case (\S+) was handed over for individual advice.*/, "errors.caseEscalated"],
  [/cannot change (\S+) from (.+) to (.+)/, "errors.cannotChange"],
  [/no supervisory authority in catalog for (\S+)/, "errors.noAuthority"],
  [/this profile has no agent.*/, "errors.noAgent"],
  [/request not sent yet/, "errors.notSentYet"],
  [/status is tracked on the main request of a case/, "errors.statusOnMain"],
  [/full name is required/, "errors.fullNameRequired"],
  [/postal address is required/, "errors.addressRequired"],
  [/country must be a 2-letter code/, "errors.countryCode"],
  [/^language must be .*/, "errors.language"],
  [/^letter language must be .*/, "errors.language"],
  [/no search configured for this broker/, "errors.searchNotConfigured"],
  [/search not cleared by catalog maintainers/, "errors.searchNotCleared"],
  [/robots\.txt disallows this page/, "errors.robotsDisallow"],
  [/no IMAP host configured/, "errors.noImap"],
  [/IMAP login failed: (.+)/, "errors.imapLogin"],
  [/^404ME is not set up yet.*/, "errors.notReady"],
  [/^invalid date: (.*)/, "errors.invalidDate"],
  [/^invalid time.*/, "errors.invalidTime"],
  [/^invalid address: (.*)/, "errors.invalidAddress"],
  [/^only https addresses can be opened.*/, "errors.httpsOnly"],
  [/^please enter a web address.*/, "errors.webAddress"],
  [/^please state who the case is handed over to.*/, "errors.escalateTo"],
  [/^deadlines could not be checked.*/, "errors.tickFailed"],
  [/^the file is larger than 50 MB.*/, "errors.fileTooLarge"],
];

/** Some core messages name statuses (English, older builds German); map them back. */
const NAMED_STATUS: Record<string, Status> = {
  Draft: "draft",
  Sent: "sent",
  Query: "query",
  Completed: "completed",
  Rejected: "rejected",
  Overdue: "overdue",
  Reminded: "reminded",
  "Complaint prepared": "complaint_drafted",
  "Complaint filed": "complaint_filed",
  "Handed over": "escalated",
  "Found again": "refound",
  Entwurf: "draft",
  Versendet: "sent",
  Rückfrage: "query",
  Erledigt: "completed",
  Abgelehnt: "rejected",
  Überfällig: "overdue",
  Erinnert: "reminded",
  "Beschwerde vorbereitet": "complaint_drafted",
  "Beschwerde eingereicht": "complaint_filed",
  Übergeben: "escalated",
  Wiedergefunden: "refound",
};

function statusArg(v: string): string {
  const st = NAMED_STATUS[v.trim()];
  if (st) return statusLabel(st);
  return has(`status.${v.trim()}`) ? statusLabel(v.trim()) : v;
}

/** Translate core error messages (English) into the UI language. */
export function localizeError(msg: string): string {
  let out = msg.trim();
  let prefix = "";
  for (const [en, key] of PREFIXES) {
    if (out.startsWith(en)) {
      prefix = key;
      out = out.slice(en.length);
      break;
    }
  }
  for (const [re, key] of KNOWN) {
    const m = out.match(re);
    if (m) {
      const [, a = "", b = "", c = ""] = m;
      if (key === "errors.caseStillOpen") return t(key, { a, b: statusArg(b) });
      if (key === "errors.cannotChange") return t(key, { a, b: statusArg(b), c: statusArg(c) });
      return t(key, { a, b, c });
    }
  }
  return prefix ? `${t(prefix)}: ${out}` : out;
}

/** "3 days ago" / "in 2 weeks" in the UI language (mono metadata, R2). */
export function fmtRelative(iso: string | null | undefined, now = Date.now()): string {
  if (!iso) return "–";
  const ms = new Date(iso).getTime() - now;
  if (Number.isNaN(ms)) return "–";
  const rtf = new Intl.RelativeTimeFormat(i18n.locale, { numeric: "auto" });
  const abs = Math.abs(ms);
  const MIN = 60_000, HOUR = 60 * MIN, DAY = 24 * HOUR;
  if (abs < HOUR) return rtf.format(Math.round(ms / MIN), "minute");
  if (abs < DAY) return rtf.format(Math.round(ms / HOUR), "hour");
  if (abs < 14 * DAY) return rtf.format(Math.round(ms / DAY), "day");
  if (abs < 60 * DAY) return rtf.format(Math.round(ms / (7 * DAY)), "week");
  return rtf.format(Math.round(ms / (30 * DAY)), "month");
}
