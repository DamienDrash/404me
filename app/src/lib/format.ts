// German labels and formatting helpers.

import type { Channel, ComplaintReason, Event, ReplyClass, RequestKind, Status } from "./types";

export const STATUS_LABEL: Record<Status, string> = {
  draft: "Entwurf",
  sent: "Versendet",
  query: "Rückfrage",
  completed: "Erledigt",
  rejected: "Abgelehnt",
  overdue: "Überfällig",
  reminded: "Erinnert",
  complaint_drafted: "Beschwerde vorbereitet",
  complaint_filed: "Beschwerde eingereicht",
  escalated: "Übergeben",
  refound: "Wiedergefunden",
};

export const ALL_STATUSES = Object.keys(STATUS_LABEL) as Status[];

/** Statuses that need the user's attention. */
export const ATTENTION: Status[] = ["draft", "query", "overdue", "rejected", "complaint_drafted", "refound"];

export const CHANNEL_LABEL: Record<Channel, string> = {
  smtp: "E-Mail",
  draft: "E-Mail (selbst versendet)",
  letter: "Brief",
  web_form: "Formular",
  portal: "Portal der Behörde",
};

export const BROKER_CHANNEL_LABEL: Record<string, string> = {
  smtp: "E-Mail",
  web_form: "Formular",
  letter: "Brief",
};

export const KIND_LABEL: Record<RequestKind, string> = {
  bundle: "Widerspruch + Löschung",
  access: "Auskunft (Art. 15)",
  reminder: "Erinnerung",
  identity_reply: "Antwort auf Rückfrage",
  complaint: "Beschwerde",
  mandate: "Vollmacht",
};

export const REPLY_LABEL: Record<ReplyClass, string> = {
  confirmed: "klingt nach Bestätigung",
  identity_query: "klingt nach Rückfrage zur Identität",
  extension: "klingt nach Fristverlängerung",
  rejected: "klingt nach Ablehnung",
  auto_reply: "automatische Eingangsbestätigung",
  unknown: "nicht eindeutig",
};

export const REASON_LABEL: Record<ComplaintReason, string> = {
  no_response: "Keine Antwort innerhalb der Frist",
  rejected: "Antrag abgelehnt",
  obstruction: "Rechtsausübung erschwert (z. B. nur Formular mit Hürden)",
  refound: "Daten nach Erledigung wieder aufgetaucht",
};

const dateFmt = new Intl.DateTimeFormat("de-DE", { day: "2-digit", month: "2-digit", year: "numeric" });
const dateTimeFmt = new Intl.DateTimeFormat("de-DE", {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
});

export function fmtDate(iso: string | null | undefined): string {
  if (!iso) return "–";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? "–" : dateFmt.format(d);
}

export function fmtDateTime(iso: string | null | undefined): string {
  if (!iso) return "–";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? "–" : dateTimeFmt.format(d);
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

function s(v: unknown): string {
  return typeof v === "string" ? v : v == null ? "" : JSON.stringify(v);
}

/** One line of German text for a timeline event. */
export function describeEvent(e: Event): string {
  const p = e.payload ?? {};
  switch (e.kind) {
    case "created":
      return `Entwurf erstellt (${KIND_LABEL[p.kind as RequestKind] ?? s(p.kind)}, ${CHANNEL_LABEL[p.channel as Channel] ?? s(p.channel)})`;
    case "sent":
      return `Versendet per ${CHANNEL_LABEL[p.channel as Channel] ?? s(p.channel)}${p.to ? ` an ${s(p.to)}` : ""}`;
    case "status":
      return `Status: ${STATUS_LABEL[p.from as Status] ?? s(p.from)} → ${STATUS_LABEL[p.to as Status] ?? s(p.to)}`;
    case "note":
      return `Notiz: ${s(p.text)}`;
    case "extension":
      return `Fristverlängerung bis ${fmtDate(s(p.until))}${p.capped ? " (auf 3 Monate begrenzt)" : ""}`;
    case "drafted":
      return `${KIND_LABEL[p.kind as RequestKind] ?? s(p.kind)} vorbereitet (${s(p.reference)})`;
    case "reply":
      return `Antwort von ${s(p.from)}: „${s(p.subject)}“ – ${REPLY_LABEL[p.suggestion as ReplyClass] ?? "nicht eingeordnet"}`;
    case "found":
      return `Wiedergefunden: ${s(p.url)}`;
    case "authority_silent":
      return "Aufsichtsbehörde seit 3 Monaten ohne Rückmeldung (Hinweis auf Art. 78 Abs. 2 DSGVO)";
    default:
      return `${e.kind}: ${s(p)}`;
  }
}

const PREFIXES: [string, string][] = [
  ["not allowed: ", "Nicht erlaubt: "],
  ["invalid input: ", "Ungültige Eingabe: "],
  ["not found: ", "Nicht gefunden: "],
  ["mail error: ", "Mail-Fehler: "],
  ["network error: ", "Netzwerkfehler: "],
  ["secret store error: ", "Schlüsselbund: "],
  ["signature check failed: ", "Signaturprüfung fehlgeschlagen: "],
  ["database error: ", "Datenbankfehler: "],
  ["I/O error: ", "Dateifehler: "],
];

const KNOWN: [RegExp, string][] = [
  [/online catalog updates are disabled in this build.*/, "Online-Updates des Katalogs sind in dieser Version abgeschaltet (kein Signaturschlüssel hinterlegt)."],
  [/no mail account configured.*/, "Kein Mailkonto eingerichtet. Unter Einstellungen einrichten oder Entwürfe selbst versenden."],
  [/no mail password stored.*/, "Kein Mail-Passwort im Schlüsselbund. Unter Einstellungen erneut eingeben."],
  [/hourly limit of (\d+) mails reached.*/, "Stundenlimit von $1 Mails erreicht – bitte später erneut senden."],
  [/rate limit: at most one search per broker and minute/, "Höchstens eine Suche je Broker und Minute."],
  [/(\S+) was already sent/, "$1 wurde bereits versendet."],
  [/(\S+) has no email recipient.*/, "$1 hat keine E-Mail-Adresse – bitte Brief oder Formular nutzen."],
  [/case (\S+) with this broker is still open \((.+)\).*/, "Vorgang $1 bei diesem Broker ist noch offen ($2) – keine doppelten Anträge."],
  [/case (\S+) was completed; a new request is only allowed after.*/, "Vorgang $1 ist erledigt. Ein neuer Antrag ist erst nach einem festgehaltenen Wiederfund möglich."],
  [/case (\S+) was handed over for individual advice.*/, "Vorgang $1 wurde zur Beratung übergeben. Ein neuer Antrag erst, wenn diese abgeschlossen ist."],
  [/cannot change (\S+) from (.+) to (.+)/, "$1 kann nicht von „$2“ auf „$3“ wechseln."],
  [/no supervisory authority in catalog for (\S+)/, "Für $1 ist keine Aufsichtsbehörde im Katalog."],
  [/this profile has no agent.*/, "Dieses Profil hat keine Vertretung – keine Vollmacht nötig."],
  [/request not sent yet/, "Der Antrag ist noch nicht versendet."],
  [/status is tracked on the main request of a case/, "Der Status gehört zum Hauptantrag des Vorgangs."],
  [/full name is required/, "Bitte den vollständigen Namen angeben."],
  [/postal address is required/, "Bitte die Anschrift angeben."],
  [/country must be a 2-letter code/, "Land bitte als 2-Buchstaben-Code (z. B. DE)."],
];

/** Translate core error messages (English) into German for the UI. */
export function deError(msg: string): string {
  let out = msg;
  let prefix = "";
  for (const [en, de] of PREFIXES) {
    if (out.startsWith(en)) {
      prefix = de;
      out = out.slice(en.length);
      break;
    }
  }
  for (const [re, de] of KNOWN) {
    if (re.test(out)) {
      return out.replace(re, de);
    }
  }
  return prefix + out;
}
