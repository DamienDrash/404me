// Fictional sample data for the browser preview (`npm run preview:mock`).
// Never real people or real brokers – the names are invented on purpose.
// Used only to look at and test the interface without the Rust backend.

import type {
  AppStatus,
  Broker,
  BrokerRow,
  BrokerTrack,
  CaseDetail,
  CaseSummary,
  CategoryView,
  Dashboard,
  Event,
  HistoryPoint,
  ListingState,
  Notices,
  Phase,
  Profile,
  Request,
  Status,
} from "../lib/types";

const DAY = 86_400_000;
const now = Date.now();
const iso = (daysAgo: number) => new Date(now - daysAgo * DAY).toISOString();

export const status: AppStatus = {
  initialized: true,
  db_exists: true,
  data_dir: "/Users/example/Library/Application Support/404ME",
  open_error: null,
  has_profiles: true,
  mail_configured: true,
  catalog_version: "2026.11.30",
  version: "1.0.0-alpha.1",
  stage: "pre-alpha",
};

export const profiles: Profile[] = [
  {
    id: "p1",
    full_name: "Erika Beispiel",
    address: "Musterweg 1, 12345 Beispielstadt",
    previous_addresses: [],
    emails: ["erika@example.org"],
    phones: [],
    birthdate: null,
    country: "DE",
    region: "BE",
    language: "de",
    letter_language: null,
    agent: null,
  },
  {
    id: "p2",
    full_name: "Max Beispiel",
    address: "Musterweg 1, 12345 Beispielstadt",
    previous_addresses: [],
    emails: ["max@example.org"],
    phones: [],
    birthdate: null,
    country: "DE",
    region: "BE",
    language: "de",
    letter_language: null,
    agent: { name: "Erika Beispiel", address: "Musterweg 1, 12345 Beispielstadt", email: "erika@example.org" },
  },
];

export const categories: CategoryView[] = [
  { id: "address-broker", label: "Adresshandel" },
  { id: "credit-agency", label: "Auskunftei" },
  { id: "people-search", label: "Personensuche" },
];

function broker(id: string, name: string, cats: string[], channel: Broker["channel"], country = "DE"): Broker {
  return {
    id,
    name,
    jurisdiction: country,
    categories: cats,
    eu_establishment: true,
    art27_representative: null,
    contacts: {
      privacy_email: channel === "smtp" ? `datenschutz@${id}.example` : null,
      dpo_email: null,
      postal: `${name}, Postfach 1, 10000 Beispielstadt`,
      web_form: channel === "web_form" ? `https://${id}.example/privacy` : null,
    },
    source: { url: `https://${id}.example/impressum`, retrieved: "2026-11-01" },
    identity: { matching_fields: ["name", "address"], known_id_demand: id === "kreditblick" },
    search: null,
    behaviour: { known_tactics: [], avg_response_days: 21 },
    supervisory_authority: "de-be",
    notes: null,
    last_verified: "2026-11-01",
    channel,
    channel_address: channel === "smtp" ? `datenschutz@${id}.example` : null,
    category_labels: cats,
    stale: false,
  };
}

export const brokers: Broker[] = [
  broker("adressquelle", "Adressquelle Beispiel GmbH", ["address-broker"], "smtp"),
  broker("datenhaus", "Datenhaus Muster AG", ["address-broker"], "smtp"),
  broker("kreditblick", "Kreditblick Beispiel KG", ["credit-agency"], "letter"),
  broker("findmich", "Findmich Personensuche", ["people-search"], "web_form"),
  broker("listenwerk", "Listenwerk Direkt GmbH", ["address-broker"], "smtp"),
  broker("postdaten", "Postdaten Muster GmbH", ["address-broker"], "smtp"),
  broker("profilnetz", "Profilnetz Europa SA", ["people-search"], "smtp", "FR"),
  broker("zielgruppe", "Zielgruppe Plus GmbH", ["address-broker"], "smtp"),
  broker("meinungsbild", "Meinungsbild Institut GmbH", ["market-research"], "smtp"),
  broker("bonitas", "Bonitas Prüfdienst AG", ["credit-agency"], "smtp"),
  broker("werbewerk", "Werbewerk Digital GmbH", ["adtech"], "smtp"),
  broker("suchdich", "Suchdich Verzeichnis KG", ["people-search"], "smtp"),
  broker("datenmarkt", "Datenmarkt Muster SE", ["data-marketplace"], "smtp", "NL"),
  broker("briefkraft", "Briefkraft Lettershop GmbH", ["address-broker"], "smtp"),
];

const LETTER = `Sehr geehrte Damen und Herren,

ich widerspreche hiermit der Verarbeitung meiner personenbezogenen Daten für Zwecke der Direktwerbung (Art. 21 Abs. 2 DSGVO) und verlange die unverzügliche Löschung aller zu meiner Person gespeicherten Daten (Art. 17 Abs. 1 lit. c und d DSGVO).

Bitte bestätigen Sie mir die Löschung bis spätestens {deadline}.

Mit freundlichen Grüßen
Erika Beispiel`;

interface Seed {
  id: string;
  broker: string;
  status: Status;
  sentDaysAgo: number | null;
  profile?: string;
}

const SEEDS: Seed[] = [
  { id: "c1", broker: "adressquelle", status: "completed", sentDaysAgo: 58 },
  { id: "c2", broker: "datenhaus", status: "overdue", sentDaysAgo: 40 },
  { id: "c3", broker: "kreditblick", status: "query", sentDaysAgo: 20 },
  { id: "c4", broker: "findmich", status: "draft", sentDaysAgo: null },
  { id: "c5", broker: "listenwerk", status: "sent", sentDaysAgo: 9 },
  { id: "c6", broker: "postdaten", status: "rejected", sentDaysAgo: 33 },
  { id: "c7", broker: "profilnetz", status: "draft", sentDaysAgo: null, profile: "p2" },
  { id: "c8", broker: "zielgruppe", status: "refound", sentDaysAgo: 120 },
  { id: "c9", broker: "meinungsbild", status: "completed", sentDaysAgo: 75 },
  { id: "c10", broker: "bonitas", status: "completed", sentDaysAgo: 96 },
  { id: "c11", broker: "werbewerk", status: "sent", sentDaysAgo: 44 },
  { id: "c12", broker: "suchdich", status: "query", sentDaysAgo: 27 },
  { id: "c13", broker: "datenmarkt", status: "completed", sentDaysAgo: 51 },
  { id: "c14", broker: "briefkraft", status: "sent", sentDaysAgo: 5 },
];

/** Days after sending until the first reply (mock), null = none yet. */
const REPLY_AFTER: Record<string, number | null> = {
  c1: 12, c2: null, c3: 6, c5: null, c6: 18, c8: 9, c9: 21, c10: 34, c11: null, c12: 4, c13: 15, c14: null,
};

export const requests: Request[] = SEEDS.map((s, i) => {
  const b = brokers.find((x) => x.id === s.broker)!;
  const sent = s.sentDaysAgo === null ? null : iso(s.sentDaysAgo);
  return {
    id: s.id,
    reference: `404ME-EX${String(i + 1).padStart(4, "0")}`,
    profile_id: s.profile ?? "p1",
    broker_id: b.id,
    kind: "bundle",
    channel: b.channel === "smtp" ? (s.status === "draft" ? "smtp" : "smtp") : b.channel,
    status: s.status,
    subject: `Widerspruch und Löschung – Ref. 404ME-EX${String(i + 1).padStart(4, "0")}`,
    body: LETTER.replace("{deadline}", sent ? new Date(new Date(sent).getTime() + 30 * DAY).toLocaleDateString("de-DE") : "–"),
    recipient: b.channel_address,
    created_at: iso((s.sentDaysAgo ?? 1) + 1),
    sent_at: sent,
    message_id: null,
    deadline_at: sent ? new Date(new Date(sent).getTime() + 30 * DAY).toISOString() : null,
    extended_until: null,
    parent_id: null,
    status_changed_at: iso(
      Math.max(
        0,
        (s.sentDaysAgo ?? 1) - (s.status === "overdue" ? 31 : (REPLY_AFTER[s.id] ?? 5) + (s.status === "completed" ? 4 : 0)),
      ),
    ),
  };
});

const NEXT: Record<Status, string> = {
  draft: "Prüfen und senden",
  sent: "Auf Antwort warten",
  query: "Rückfrage beantworten",
  completed: "Nichts zu tun",
  rejected: "Beschwerde prüfen",
  overdue: "Erinnerung senden",
  reminded: "Auf Antwort warten",
  complaint_drafted: "Beschwerde einreichen",
  complaint_filed: "Auf Behörde warten",
  escalated: "Bei Beratung",
  refound: "Neuen Antrag stellen",
};

export function summaries(): CaseSummary[] {
  return requests.map((r) => ({
    case: r,
    broker_name: brokers.find((b) => b.id === r.broker_id)!.name,
    next_step: NEXT[r.status],
    due: r.deadline_at,
  }));
}

function events(r: Request): Event[] {
  const out: Event[] = [{ id: 1, request_id: r.id, at: r.created_at, kind: "created", payload: { kind: r.kind, channel: r.channel } }];
  if (r.sent_at) out.push({ id: 2, request_id: r.id, at: r.sent_at, kind: "sent", payload: { channel: r.channel, to: r.recipient } });
  if (r.status !== "draft" && r.status !== "sent")
    out.push({ id: 3, request_id: r.id, at: r.status_changed_at, kind: "status", payload: { from: "sent", to: r.status } });
  return out;
}

export function detail(id: string): CaseDetail {
  const r = requests.find((x) => x.id === id)!;
  return {
    case: r,
    next_step: NEXT[r.status],
    due: r.deadline_at,
    children: [],
    events: events(r),
    evidence: [],
    findings: [],
    broker: brokers.find((b) => b.id === r.broker_id) ?? null,
    profile: profiles.find((p) => p.id === r.profile_id) ?? null,
    authority: {
      id: "de-be",
      country: "DE",
      region: "BE",
      scope: "private",
      name: "Beispielbehörde für Datenschutz",
      short_name: "BfD-Beispiel",
      postal: null,
      email: null,
      website: "https://authority.example",
      complaint_url: null,
      source: null,
    },
    mail_configured: true,
    transitions: r.status === "draft" ? [] : ["completed", "query", "rejected", "escalated"],
    unreviewed: r.profile_id === "p2" ? [[r.id, "fr"]] : [],
  };
}

const STATE: Record<Status, ListingState> = {
  draft: "unknown",
  sent: "unknown",
  query: "in_progress",
  completed: "removed",
  rejected: "stuck",
  overdue: "stuck",
  reminded: "stuck",
  complaint_drafted: "stuck",
  complaint_filed: "stuck",
  escalated: "stuck",
  refound: "listed_again",
};
const PHASE_OF: Partial<Record<Status, Phase>> = {
  draft: "found",
  sent: "requested",
  query: "answered",
  completed: "done",
  rejected: "stuck",
  overdue: "stuck",
  reminded: "stuck",
  complaint_drafted: "stuck",
  complaint_filed: "stuck",
  escalated: "stuck",
  refound: "refound",
};
const ALL: ListingState[] = ["unknown", "listed", "in_progress", "removed", "not_listed", "listed_again", "stuck"];

export function dashboard(profileId: string | null): Dashboard {
  const rs = requests.filter((r) => !profileId || r.profile_id === profileId);
  const rows: BrokerRow[] = rs.map((r) => ({
    profile_id: r.profile_id,
    broker_id: r.broker_id,
    broker_name: brokers.find((b) => b.id === r.broker_id)!.name,
    country: brokers.find((b) => b.id === r.broker_id)!.jurisdiction,
    case_id: r.id,
    reference: r.reference,
    status: r.status,
    state: STATE[r.status],
    state_label: STATE[r.status],
    since: r.status_changed_at,
    source: r.status === "completed" ? { kind: "reply", at: r.status_changed_at, url: null } : { kind: "status", at: r.status_changed_at, url: null },
    next_step: NEXT[r.status],
    due: r.deadline_at,
    recheck_at: r.status === "completed" ? iso(-120) : null,
    contacted: r.sent_at !== null,
  }));
  const counts = ALL.map((s) => [s, rows.filter((x) => x.state === s).length] as [ListingState, number]);
  const contacted = rows.filter((x) => x.contacted).length;
  const done = rows.filter((x) => x.state === "removed" || x.state === "not_listed").length;
  const history: HistoryPoint[] = [];
  for (let w = 9; w >= 0; w--) {
    const k = 9 - w;
    history.push({
      week: new Date(now - w * 7 * DAY).toISOString().slice(0, 10),
      counts: [
        ["unknown", Math.max(1, 6 - k)],
        ["in_progress", k > 3 ? 1 : 0],
        ["removed", k > 5 ? 1 : 0],
        ["stuck", k > 4 ? Math.min(2, k - 4) : 0],
        ["listed_again", k > 7 ? 1 : 0],
      ],
    });
  }
  // Tracks: phase per week, replayed from the seed timeline.
  const WEEKS = 18;
  const weekStart = (w: number) => now - (WEEKS - 1 - w) * 7 * DAY;
  const tracks: BrokerTrack[] = rs.map((r) => {
    const sentDays = r.sent_at ? (now - new Date(r.sent_at).getTime()) / DAY : null;
    const replyAfter = REPLY_AFTER[r.id] ?? null;
    const createdDays = (now - new Date(r.created_at).getTime()) / DAY;
    const finalDays = (now - new Date(r.status_changed_at).getTime()) / DAY;
    const phases: (Phase | null)[] = [];
    for (let w = 0; w < WEEKS; w++) {
      const ago = (now - weekStart(w)) / DAY - 7;
      let p: Phase | null = null;
      if (ago < createdDays + 10) p = "found";
      if (sentDays !== null && ago <= sentDays) p = "requested";
      if (sentDays !== null && replyAfter !== null && ago <= sentDays - replyAfter) p = "answered";
      if (ago <= finalDays) p = PHASE_OF[r.status] ?? p;
      if (w === WEEKS - 1) p = PHASE_OF[r.status] ?? p;
      phases.push(p);
    }
    const sent = r.sent_at;
    return {
      profile_id: r.profile_id,
      broker_id: r.broker_id,
      broker_name: brokers.find((b) => b.id === r.broker_id)!.name,
      category: brokers.find((b) => b.id === r.broker_id)!.categories[0],
      case_id: r.id,
      phases,
      sent_at: sent,
      replied_at: sent && replyAfter !== null ? new Date(new Date(sent).getTime() + replyAfter * DAY).toISOString() : null,
      done_at: r.status === "completed" ? r.status_changed_at : null,
    };
  });
  history.length = 0;
  for (let w = 0; w < WEEKS; w++) {
    history.push({
      week: new Date(weekStart(w)).toISOString().slice(0, 10),
      counts: ALL.map((s) => [s, rows.filter((x) => x.state === s).length] as [ListingState, number]),
    });
  }
  return {
    generated_at: new Date(now).toISOString(),
    profile_id: profileId,
    totals: { counts, contacted, done, attention: rows.filter((x) => x.state === "stuck" || x.state === "listed_again").length, progress: contacted ? done / contacted : null },
    brokers: rows,
    history,
    tracks,
    feed: rs
      .filter((r) => r.sent_at)
      .map((r) => ({
        at: r.status_changed_at,
        profile_id: r.profile_id,
        broker_id: r.broker_id,
        broker_name: brokers.find((b) => b.id === r.broker_id)!.name,
        reference: r.reference,
        case_id: r.id,
        text: NEXT[r.status],
      })),
    recheck_months: 6,
  };
}

export const notices: Notices = {
  overdue: ["404ME-EX0002"],
  reminders: [],
  complaints: [],
  authority_silent: [],
  recheck: [],
  last_tick: iso(0),
  last_error: null,
};
