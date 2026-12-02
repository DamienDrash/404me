// Fictional sample data for the browser preview (`npm run preview:mock`).
// Never real people or real brokers – the names are invented on purpose.
// Used only to look at and test the interface without the Rust backend.

import type {
  AppStatus,
  BreachListInfo,
  Broker,
  BrokerRow,
  BrokerTrack,
  CaseDetail,
  CaseSummary,
  CategoryView,
  Controller,
  Dashboard,
  Event,
  HistoryPoint,
  Leak,
  ImportCandidate,
  LeakCheck,
  LeakSearchStatus,
  LeakState,
  LeakView,
  ListingState,
  MailService,
  Notices,
  Phase,
  Profile,
  Request,
  ServicePickup,
  ServiceReport,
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
  stage: "alpha",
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
  return [...requests, ...leakRequests].map((r) => ({
    case: r,
    broker_name: brokerOf(r.broker_id)?.name ?? r.broker_id,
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
  const r = [...requests, ...leakRequests].find((x) => x.id === id)!;
  return {
    case: r,
    next_step: NEXT[r.status],
    due: r.deadline_at,
    children: [],
    events: events(r),
    evidence: [],
    findings: [],
    broker: brokerOf(r.broker_id),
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
    languages: [[r.id, r.profile_id === "p2" ? "fr" : "de"]],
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

// ------------------------------------------------------------------ data leaks
// Invented leaks for the preview. Texts that the core translates (data classes,
// step titles and help) are given here in German, as the core would deliver them.

export const breachInfo: BreachListInfo = {
  fetched_at: iso(2),
  count: 912,
  hibp_ready: false,
  attribution: "Leak data: Have I Been Pwned (https://haveibeenpwned.com), licensed CC BY 4.0",
  license_url: "https://creativecommons.org/licenses/by/4.0/",
};

const STEP_TEXT: Record<string, [string, string]> = {
  "change-password": ["Passwort für diesen Dienst ändern", "Setze beim Dienst ein neues, einmaliges Passwort. Nutzt du ihn nicht mehr, lösche das Konto."],
  "reused-passwords": ["Gleiches Passwort überall sonst ändern", "Angreifer probieren geleakte Passwörter bei anderen Diensten aus. Ändere es überall, wo du dasselbe oder ein ähnliches verwendet hast; ein Passwort-Manager hilft."],
  "enable-2fa": ["Zwei-Faktor-Anmeldung einschalten", "Mit einem zweiten Faktor (App, Sicherheitsschlüssel) reicht ein geleaktes Passwort allein nicht, um in dein Konto zu kommen."],
  "check-payments": ["Konto- und Kartenauszüge prüfen", "Achte auf Zahlungen, die du nicht veranlasst hast. Informiere Bank oder Kartenausgeber; sind Kartendaten geleakt, lass die Karte ersetzen."],
  "identity-theft": ["Auf Identitätsdiebstahl achten", "Mit Ausweis- oder Geburtsdaten und Anschrift können andere in deinem Namen Verträge abschließen. Achte auf unerwartete Briefe, Rechnungen oder Mahnungen und erstatte im Fall Anzeige bei der Polizei."],
  "credit-report": ["Bei Auskunfteien nachfragen", "Eine kostenlose Auskunft (Art. 15 DSGVO) bei den Auskunfteien zeigt Verträge oder Anfragen in deinem Namen. 404ME schreibt diese Anträge für dich."],
  "phishing-email": ["Mit Phishing-Mails rechnen", "Geleakte Adressen bekommen gefälschte Mails, die das Leck als Vorwand nutzen. Öffne keine Links oder Anhänge in unerwarteten Mails; tippe Adressen selbst ein."],
  "phishing-sms": ["Mit gefälschten SMS und Anrufen rechnen", "Geleakte Telefonnummern bekommen gefälschte SMS und Anrufe. Öffne keine Links in SMS und gib Codes aus SMS nie weiter."],
  "request-access": ["Das Unternehmen fragen, was mit deinen Daten geschah", "Ein Auskunftsantrag (Art. 15 DSGVO) zeigt, welche deiner Daten betroffen waren und was das Unternehmen unternommen hat. Er ist auch die Grundlage für Schadensersatz oder eine Beschwerde."],
};

interface LeakSeed {
  leak: Leak;
  title: string;
  domain: string;
  date: string;
  pwn: number;
  description: string;
  classes: string[];
  flags: string[];
  steps: string[];
  controller: Controller | null;
}

const LEAK_SEEDS: LeakSeed[] = [
  {
    leak: { id: "l1", profile_id: "p1", breach: "Adobe", source: "hibp_account", matched: "erika@example.org", found_at: iso(12), confirmed: true, state: "open", steps_done: ["change-password", "enable-2fa"], case_id: "lc1" },
    title: "Adobe 2013",
    domain: "adobe.example",
    date: "2013-10-04",
    pwn: 152_445_165,
    description:
      "In October 2013, 153 million accounts were breached with each containing an internal ID, username, email, encrypted password and a password hint in plain text. (Invented sample text for the preview.)",
    classes: ["E-Mail-Adressen", "Passwort-Hinweise", "Passwörter", "Benutzernamen"],
    flags: [],
    steps: ["change-password", "reused-passwords", "enable-2fa", "phishing-email", "request-access"],
    controller: { name: "Beispiel Software Ireland Ltd", email: "privacy@adobe.example", postal: null, country: "IE" },
  },
  {
    leak: { id: "l2", profile_id: "p1", breach: "ShopGmbH", source: "domain", matched: "shop.example", found_at: iso(3), confirmed: false, state: "open", steps_done: [], case_id: null },
    title: "Shop GmbH 2024",
    domain: "shop.example",
    date: "2024-02-01",
    pwn: 48_210,
    description:
      "In February 2024, the online shop suffered a data breach that exposed customer names, postal addresses, dates of birth, phone numbers and partial card data. (Invented sample text for the preview.)",
    classes: ["Namen", "Postanschriften", "Geburtsdaten", "Telefonnummern", "Teile von Kreditkartendaten", "Einkäufe", "IP-Adressen"],
    flags: [],
    steps: ["check-payments", "identity-theft", "credit-report", "phishing-sms", "request-access"],
    controller: null,
  },
  {
    leak: { id: "l3", profile_id: "p1", breach: "Sammelliste2019", source: "hibp_account", matched: "erika@example.org", found_at: iso(12), confirmed: true, state: "open", steps_done: [], case_id: null },
    title: "Sammelliste #1",
    domain: "",
    date: "2019-01-07",
    pwn: 772_904_991,
    description: "A large collection of email addresses and passwords from many sources, circulated on a hacking forum. (Invented sample text for the preview.)",
    classes: ["E-Mail-Adressen", "Passwörter"],
    flags: ["unverified", "spam_list"],
    steps: ["change-password", "reused-passwords", "enable-2fa", "phishing-email"],
    controller: null,
  },
  {
    leak: { id: "l4", profile_id: "p1", breach: "Beispielforum", source: "mailbox", matched: "beispielforum.example", found_at: iso(30), confirmed: false, state: "done", steps_done: ["change-password", "phishing-email"], case_id: null },
    title: "Beispielforum",
    domain: "beispielforum.example",
    date: "2021-06-15",
    pwn: 310_000,
    description: "In June 2021, the forum's database was posted publicly. (Invented sample text for the preview.)",
    classes: ["E-Mail-Adressen", "Passwörter"],
    flags: ["sensitive"],
    steps: ["change-password", "phishing-email", "request-access"],
    controller: null,
  },
  {
    leak: { id: "l5", profile_id: "p2", breach: "Reiseportal", source: "hibp_account", matched: "max@example.org", found_at: iso(20), confirmed: true, state: "open", steps_done: [], case_id: "lc2" },
    title: "Reiseportal 2022",
    domain: "reiseportal.example",
    date: "2022-09-12",
    pwn: 1_200_000,
    description: "In September 2022, a travel portal exposed booking records. (Invented sample text for the preview.)",
    classes: ["E-Mail-Adressen", "Namen", "Telefonnummern", "Reisepassnummern"],
    flags: [],
    steps: ["identity-theft", "credit-report", "phishing-email", "phishing-sms", "request-access"],
    controller: { name: "Reiseportal Beispiel GmbH", email: "datenschutz@reiseportal.example", postal: null, country: "DE" },
  },
];

const leakState = LEAK_SEEDS.map((x) => ({ ...x, leak: { ...x.leak } }));

function leakRequest(id: string, ref: string, profile: string, breach: string, to: string, sentDaysAgo: number | null): Request {
  const sent = sentDaysAgo === null ? null : iso(sentDaysAgo);
  return {
    id,
    reference: ref,
    profile_id: profile,
    broker_id: `leak:${breach}`,
    kind: "leak_access",
    channel: "smtp",
    status: sent ? "sent" : "draft",
    subject: `Auskunft zum Datenleck – Ref. ${ref}`,
    body: `Sehr geehrte Damen und Herren,\n\nnach dem Datenleck „${breach}“ verlange ich Auskunft nach Art. 15 DSGVO, welche meiner Daten betroffen waren.\n\nMit freundlichen Grüßen\nErika Beispiel`,
    recipient: to,
    created_at: iso((sentDaysAgo ?? 0) + 1),
    sent_at: sent,
    message_id: null,
    deadline_at: sent ? new Date(new Date(sent).getTime() + 30 * DAY).toISOString() : null,
    extended_until: null,
    parent_id: null,
    status_changed_at: sent ?? iso(0),
  };
}

export const leakRequests: Request[] = [
  leakRequest("lc1", "404ME-LK0001", "p1", "Adobe", "privacy@adobe.example", 9),
  leakRequest("lc2", "404ME-LK0002", "p2", "Reiseportal", "datenschutz@reiseportal.example", 15),
];

/** The broker a case is addressed to; leak cases resolve to the company behind the leak. */
export function brokerOf(id: string): Broker | null {
  const b = brokers.find((x) => x.id === id);
  if (b) return b;
  const seed = leakState.find((x) => `leak:${x.leak.breach}` === id);
  if (!seed?.controller) return null;
  const lb = broker(id, seed.controller.name, [], "smtp", seed.controller.country ?? "DE");
  lb.contacts.privacy_email = lb.channel_address = seed.controller.email;
  return lb;
}

function leakView(x: LeakSeed): LeakView {
  const req = x.leak.case_id ? (leakRequests.find((r) => r.id === x.leak.case_id) ?? null) : null;
  const sent = !!req?.sent_at;
  const own = !profiles.find((p) => p.id === x.leak.profile_id)?.agent;
  return {
    leak: x.leak,
    title: x.title,
    domain: x.domain,
    breach_date: x.date,
    pwn_count: x.pwn,
    description: x.description,
    data_classes: x.classes,
    flags: x.flags,
    url: `https://haveibeenpwned.com/Breach/${x.leak.breach}`,
    steps: x.steps.map((k) => ({
      key: k,
      group: k === "request-access" ? "rights" : "protect",
      title: STEP_TEXT[k][0],
      help: STEP_TEXT[k][1],
      done: x.leak.steps_done.includes(k) || (k === "request-access" && sent),
    })),
    controller: x.controller,
    can_write: !!x.domain && !x.flags.includes("spam_list"),
    case: req
      ? { case: req, broker_name: x.controller?.name ?? x.title, next_step: req.sent_at ? "Auf Antwort warten" : "Prüfen und senden", due: req.deadline_at }
      : null,
    can_claim_damages: x.leak.confirmed && sent && own,
    can_complain: x.leak.confirmed && sent,
    unknown: false,
    attribution: breachInfo.attribution,
  };
}

function leakSeed(id: unknown): LeakSeed {
  const x = leakState.find((l) => l.leak.id === id);
  if (!x) throw `not found: ${String(id)}`;
  return x;
}

export function leakViews(profileId: string | null): LeakView[] {
  return leakState
    .filter((x) => !profileId || x.leak.profile_id === profileId)
    .map(leakView)
    .sort((a, b) => (b.breach_date ?? "").localeCompare(a.breach_date ?? ""));
}

/** A coded error as the Tauri commands send it. */
const coded = (code: string, kind: string, message: string) => ({ code, kind, args: [], message });

export const leakOps = {
  view: (id: unknown) => leakView(leakSeed(id)),
  setStep(id: unknown, step: string, done: boolean): Leak {
    const x = leakSeed(id);
    x.leak.steps_done = x.leak.steps_done.filter((s) => s !== step).concat(done ? [step] : []);
    return x.leak;
  },
  setState(id: unknown, state: LeakState): Leak {
    const x = leakSeed(id);
    x.leak.state = state;
    return x.leak;
  },
  confirm(id: unknown): Leak {
    const x = leakSeed(id);
    x.leak.confirmed = true;
    return x.leak;
  },
  setController(id: unknown, c: Controller): Controller {
    const x = leakSeed(id);
    if (c.name.trim().length < 2) throw coded("controllerName", "invalid", "the company's name is required");
    if (!c.email && !c.postal) throw coded("controllerContact", "invalid", "an email address or postal address is required");
    x.controller = { ...c, country: c.country?.toUpperCase() ?? null };
    return x.controller;
  },
  draftRequest(id: unknown): Request {
    const x = leakSeed(id);
    if (!x.controller) throw coded("controllerMissing", "notFound", "enter whom to write to first");
    const n = leakRequests.length + 1;
    const r = leakRequest(`lc${n}`, `404ME-LK${String(n).padStart(4, "0")}`, x.leak.profile_id, x.leak.breach, x.controller.email ?? "", null);
    leakRequests.push(r);
    x.leak.case_id = r.id;
    return r;
  },
  /** Services named by the user: matched against the sample leaks by name. */
  checkDomains(profileId: string, domains: string[]): LeakCheck {
    const hit = leakState.filter(
      (x) => x.leak.profile_id === profileId && x.domain && domains.some((d) => d.toLowerCase().includes(x.domain.split(".")[0])),
    );
    return { found: [], known: hit.length, unknown_breaches: [] };
  },
};

// ------------------------------------------------------------------ free leak searches
// One HPI result mail with one leak of the list and one that is not in it.

const hpiReport: ServiceReport = {
  service: "hpi",
  email: "erika@example.org",
  received_at: iso(4),
  found: true,
  sender_verified: true,
  layout_known: true,
  entries: [
    { name: "adobe.com", domain: "adobe.com", date: "Okt. 2013", verified: true, data: ["Email addresses", "Passwords", "Password hints"], breach: "Adobe" },
    { name: "Unknown (Exploit.in Compilation)", date: "2016", verified: false, data: ["Email addresses", "Passwords"] },
  ],
};

const search = {
  reports: { p1: [hpiReport] } as Record<string, ServiceReport[]>,
  opened: {} as Record<string, [MailService, string][]>,
  xon: false,
};

export const leakSearch = {
  status(profileId: string): LeakSearchStatus {
    return {
      reports: search.reports[profileId] ?? [],
      opened: search.opened[profileId] ?? [],
      xon_ready: search.xon,
      can_pick_up: status.mail_configured,
    };
  },
  open(profileId: string, service: string): null {
    if (service !== "hibp_search") {
      const list = (search.opened[profileId] ?? []).filter(([s]) => s !== service);
      search.opened[profileId] = [...list, [service as MailService, new Date().toISOString()]];
    }
    return null;
  },
  pickUp(profileId: string): ServicePickup {
    if (!profiles.find((p) => p.id === profileId)?.emails.length) throw coded("noEmails", "invalid", "this person has no email address to search for");
    return { reports: [], check: { found: [], known: 0, unknown_breaches: [], unmatched: [] } };
  },
  preview(text: string): ImportCandidate[] {
    if (text.length > 200_000) throw coded("importTooLong", "invalid", "the pasted text is too long");
    return /adobe/i.test(text) ? [{ breach: "Adobe", title: "Adobe", domain: "adobe.com", breach_date: "2013-10-04" }] : [];
  },
  importLeaks(profileId: string, email: string, breaches: string[]): LeakCheck {
    if (!profiles.find((p) => p.id === profileId)?.emails.includes(email)) throw coded("importEmail", "invalid", "choose one of this person's email addresses");
    const known = leakState.filter((x) => x.leak.profile_id === profileId && breaches.includes(x.leak.breach)).length;
    return { found: [], known, unknown_breaches: breaches.filter((b) => b !== "Adobe"), unmatched: [] };
  },
  setXon(consent: boolean): null {
    search.xon = consent;
    return null;
  },
  checkXon(): LeakCheck {
    if (!search.xon) throw coded("xonConsent", "policy", "agree first");
    return { found: [], known: 1, unknown_breaches: [], unmatched: ["Exploit.in"] };
  },
};
