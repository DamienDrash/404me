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

/** Whether the day of `iso` is over (a deadline includes its last day). */
export function isPast(iso: string | null | undefined): boolean {
  return !!iso && addMonths(iso, 0) < today();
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

/** Error kinds of the core (`Error::kind`) → i18n key of the prefix. */
const KIND_PREFIX: Record<string, string> = {
  notAllowed: "errors.prefix.notAllowed",
  invalid: "errors.prefix.invalid",
  notFound: "errors.prefix.notFound",
  mail: "errors.prefix.mail",
  network: "errors.prefix.network",
  secret: "errors.prefix.secret",
  signature: "errors.prefix.signature",
  database: "errors.prefix.database",
  io: "errors.prefix.io",
};

/** Codes whose arguments name a status (`Status::as_str`): position → translate. */
const STATUS_ARGS: Record<string, number[]> = {
  caseStillOpen: [1],
  cannotChange: [1, 2],
};

/**
 * Plain-text messages that are not errors with a code: search refusals of the
 * core (`SearchOutcome::NotAllowed`) and the text of a failed deadline check.
 */
const KNOWN: [RegExp, string][] = [
  [/no search configured for this broker/, "errors.searchNotConfigured"],
  [/search not cleared by catalog maintainers/, "errors.searchNotCleared"],
  [/robots\.txt disallows this page/, "errors.robotsDisallow"],
];

/** English prefixes in plain-text core messages (thiserror) → kind. */
const TEXT_PREFIX: [string, string][] = [
  ["not allowed: ", "notAllowed"],
  ["invalid input: ", "invalid"],
  ["not found: ", "notFound"],
  ["mail error: ", "mail"],
  ["network error: ", "network"],
  ["secret store error: ", "secret"],
  ["signature check failed: ", "signature"],
  ["database error: ", "database"],
  ["I/O error: ", "io"],
];

interface Coded {
  code: string | null;
  kind?: string;
  args: string[];
  message: string;
}

function isCoded(e: unknown): e is Coded {
  return typeof e === "object" && e !== null && "message" in e && "args" in e && "code" in e;
}

function fromCode(e: Coded): string {
  if (e.code && has(`errors.${e.code}`)) {
    const st = STATUS_ARGS[e.code] ?? [];
    const v = e.args.map((x, i) => (st.includes(i) && has(`status.${x}`) ? statusLabel(x as Status) : x));
    return t(`errors.${e.code}`, { a: v[0] ?? "", b: v[1] ?? "", c: v[2] ?? "" });
  }
  const prefix = e.kind ? KIND_PREFIX[e.kind] : undefined;
  return prefix ? `${t(prefix)}: ${e.message}` : e.message;
}

/**
 * Translate an error into the UI language (M2.4). Errors from Tauri commands
 * carry a stable code; plain strings (search refusals, the deadline check)
 * are matched by their English text.
 */
export function localizeError(e: unknown): string {
  if (isCoded(e)) return fromCode(e);
  let out = (typeof e === "string" ? e : e instanceof Error ? e.message : String(e)).trim();
  let kind = "";
  for (const [en, k] of TEXT_PREFIX) {
    if (out.startsWith(en)) {
      kind = k;
      out = out.slice(en.length);
      break;
    }
  }
  for (const [re, key] of KNOWN) if (re.test(out)) return t(key);
  return fromCode({ code: null, kind, args: [], message: out });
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
