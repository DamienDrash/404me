# Dashboard – where you are listed, and progress over time

Status: **built** (unreleased, see `CHANGELOG.md`). Work items D1–D7 are tracked as M1.14 in `ROADMAP.md`; the decisions at the end of this document were taken on 30 Nov 2026. How to use it: [USER-GUIDE.md](USER-GUIDE.md#dashboard).

## Goal

One screen that answers three questions at a glance:

1. **Where am I listed?** For every broker: listed, removed, not listed, unknown, or listed again.
2. **How far along am I?** Counts and one progress figure.
3. **What happened when?** A history of every change: when it was found, requested, confirmed or found again.

## Principle: only what is evidenced

404ME must never claim more than it knows. A request that has been sent does not prove a listing, and silence does not prove a deletion. The dashboard therefore shows a **listing state** derived only from evidence that is already stored:

| Listing state | Evidence required | Example |
|---|---|---|
| **Unknown** | none yet (request drafted or sent, no reply) | "Request sent 3 Nov, no reply" |
| **Listed** | a finding (`404me found`, search hit) **or** a broker reply showing data is held | "Found on 2 Nov (link)" |
| **Removal in progress** | listed + an open request | "Listed · deadline 3 Dec" |
| **Removed** | broker confirmed deletion (reply classified *Confirmed*, case *Completed*) | "Deleted, confirmed 18 Nov" |
| **Not listed** | broker states that it holds **no data** (new reply class, see below) | "Broker: no data held (12 Nov)" |
| **Listed again** | finding after a completed case (*Refound*) | "Found again 4 Feb" |
| **Stuck** | rejected, overdue, complaint or escalated | "Complaint filed 1 Dec" |

Each state shows its source ("according to the broker's reply of …", "your finding of …") and links to the evidence. This is presentation of stored facts, not a legal assessment, so the RDG guard rail is not touched.

## Starting point (before the dashboard was built)

- `requests`, `events` (timestamped, with payload), `findings` and `evidence` tables hold everything needed for the history. No snapshots are required: the history is **replayed from events**, so it is always consistent with the cases.
- Statuses `Completed`, `Refound`, `Rejected`, `Overdue`, `ComplaintFiled`, `Escalated` exist.
- `Engine::summaries()` gives the current state per case; the Overview screen lists cases.

## Gaps that were closed

1. **"No data held" is not distinguished from "deleted".** Both end as *Completed*. New reply class `NoData` (classifier patterns in all 8 languages) and an `outcome` (`deleted` | `no_data`) recorded in the completion event; set automatically from the reply class, changeable by the user.
2. **Re-check reminder.** "Removed" is a snapshot. A configurable re-check (default 6 months after completion, 1–24 allowed) reminds the user to search again; a new finding moves the broker to *Listed again*.
3. **Aggregation and history** in the core (below).

## Design

### Core (`four04me-core`)

- `enum ListingState { Unknown, Listed, InProgress, Removed, NotListed, ListedAgain, Stuck }`
- `Engine::dashboard(profile: Option<&str>, lang) -> Dashboard`:
  - `brokers: Vec<BrokerRow>` – broker, country, category, state, since, last event, next step, due date, evidence ids
  - `totals` per state, plus **progress** = (Removed + NotListed) / (all brokers contacted), shown together with the absolute numbers, never alone
  - `history: Vec<HistoryPoint>` – per week: count per state, computed by replaying events in order
  - `feed: Vec<FeedItem>` – latest changes, dated with the real event date (`event_date()` already used for complaints)
- Pure function over stored data; no new table. Migration 3 only if the `outcome` cannot live in the event payload (it can).

### Desktop app

New first screen **Dashboard** (the current Overview stays as "Cases"):

- **Summary row:** contacted · listed · in progress · removed · not listed · needs attention, plus the progress figure.
- **Progress over time:** stacked area chart of listing states per week, drawn as plain SVG in Svelte (no chart library from a CDN, no network). With a table view for screen readers (counts per week).
- **Where you are listed:** table of brokers with state badge, since-date, next step; filter by profile, country, category, state; click opens the case.
- **History:** chronological feed ("18 Nov – SCHUFA confirmed deletion"), filterable by broker.
- **Re-check due:** brokers whose removal is older than the re-check interval.
- Profile switcher; "all profiles" shows totals only (useful for organisations, no mixing of personal details).

### Command line

- `404me dashboard [--profile P] [--json]` – progress, per-state counts, the broker table with source and next step, re-checks due; `--json` for scripts. (`404me status` stays the case list.)
- `404me history [--profile P] [--broker B] [--limit N]` – the feed, newest first.
- `404me outcome <ref> deleted|no-data` – correct how a completed case ended.
- `404me recheck [MONTHS]` – show or set the re-check interval; `404me tick` reports re-checks that became due.

### MCP server

- Read tool `get_dashboard` (also in `--read-only`): totals, progress, broker states and dates. No addresses, no letter text – the smallest output that answers "how am I doing?".

### Export

- The dossier timeline starts with the broker's current listing state and its source.
- Not built: a separate HTML export. The dossier ZIP and `dashboard --json` cover printing and sharing; an HTML export can follow after 1.0 if users ask for it.

## Privacy and guard rails

- Everything is computed locally from the encrypted database; nothing leaves the device.
- "Not listed" and "Removed" are only ever shown with their source. Unknown stays unknown.
- No automatic searching beyond the existing approved-sites rule; re-check means a reminder, not a crawler.

## Languages and accessibility

- All labels in the 8 languages; state names added to `crates/core/locales` and `app/src/locales`.
- Colour is never the only signal: every state has a text label and an icon; chart has a data table alternative; keyboard navigation for filters and rows.

## Tests and evidence

- Core: `dashboard()` against fixture event sequences (each state, transitions, Refound, NoData), history replay is deterministic, totals equal the broker rows.
- Classifier: `NoData` examples in all 8 languages.
- CLI: `dashboard --json` in the functional run. MCP: `get_dashboard` in the tool-list and read-only tests.
- App: `npm run check:i18n`, build without warnings, click-through recorded in PO-STATUS.

## Work items

| ID | Item | Depends on |
|---|---|---|
| D1 | Reply class `NoData`, completion `outcome`, classifier patterns in 8 languages | – |
| D2 | `ListingState`, `Engine::dashboard()` with history replay and feed | D1 |
| D3 | `404me dashboard`, `history`, `outcome`, `recheck` | D2 |
| D4 | MCP tool `get_dashboard` | D2 |
| D5 | App screen Dashboard (summary, SVG chart with table, broker table, feed) | D2 |
| D6 | Re-check interval setting and reminder | D2 |
| D7 | State line in the dossier, docs, functional run (HTML export dropped) | D3–D6 |

## Decisions (30 Nov 2026)

1. Re-check interval: **6 months** by default, adjustable from 1 to 24 months (settings / `404me recheck`).
2. The dashboard **is the start screen**; the former overview is now "Cases".
3. "Not listed" **counts as progress**, shown separately from "Removed".
