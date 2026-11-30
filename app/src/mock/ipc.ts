// Mock backend for the browser preview (`npm run preview:mock`). Answers the
// Tauri commands with the fictional fixtures; actions change the in-memory
// state so flows (send, set status) can be clicked through. Never bundled
// into the app: main.ts imports it only in the "mock" Vite mode.

import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import * as fx from "./fixtures";
import type { Status } from "../lib/types";

type Args = Record<string, unknown>;

function find(id: unknown) {
  const r = fx.requests.find((x) => x.id === id);
  if (!r) throw `not found: ${String(id)}`;
  return r;
}

const handlers: Record<string, (a: Args) => unknown> = {
  app_status: () => fx.status,
  list_profiles: () => fx.profiles,
  get_notices: () => fx.notices,
  ack_notices: () => ({ ...fx.notices, overdue: [], reminders: [], complaints: [] }),
  get_dashboard: (a) => fx.dashboard((a.profileId as string | null) ?? null),
  list_cases: () => fx.summaries(),
  get_case: (a) => fx.detail(a.id as string),
  get_request: (a) => find(a.id),
  list_brokers: () => fx.brokers,
  list_categories: () => fx.categories,
  list_authorities: () => [],
  catalog_info: () => ({ version: "2026.11.30", brokers: fx.brokers.length, authorities: 1 }),
  get_mail_config: () => ({
    config: {
      from_name: "Erika Beispiel",
      from_email: "erika@example.org",
      smtp_host: "smtp.example.org",
      smtp_port: 465,
      smtp_security: "tls",
      username: "erika@example.org",
      imap_host: "imap.example.org",
      imap_port: 993,
      max_per_hour: 20,
    },
    has_password: true,
    has_imap_password: true,
  }),
  get_recheck_months: () => 6,
  set_recheck_months: () => null,
  search_sites: () => [
    { broker_id: "das-oertliche", name: "pdm solutions GmbH (Das Örtliche)", cleared: true, opted_in: false },
    { broker_id: "11880-internet-services", name: "11880 Internet Services AG", cleared: false, opted_in: false },
    { broker_id: "radaris", name: "Radaris", cleared: false, opted_in: false },
    { broker_id: "spokeo", name: "Spokeo, Inc.", cleared: false, opted_in: false },
  ],
  set_search_opt_in: () => null,
  sendable_drafts: () =>
    fx.requests
      .filter((r) => r.status === "draft" && r.recipient)
      .map((r) => ({ id: r.id, reference: r.reference, kind: r.kind, broker_name: fx.brokers.find((b) => b.id === r.broker_id)!.name, recipient: r.recipient! })),
  send_request: (a) => {
    const r = find(a.id);
    r.status = "sent";
    r.sent_at = r.status_changed_at = new Date().toISOString();
    return r;
  },
  send_requests: (a) =>
    (a.ids as string[]).map((id) => {
      const r = find(id);
      r.status = "sent";
      r.sent_at = r.status_changed_at = new Date().toISOString();
      return { id, reference: r.reference, ok: true, error: null };
    }),
  set_status: (a) => {
    const r = find(a.id);
    r.status = a.status as Status;
    r.status_changed_at = new Date().toISOString();
    return r;
  },
  tick_now: () => ({ overdue: [], reminders_drafted: [], complaints_drafted: [], authority_silent: [], recheck_due: [] }),
  create_requests: () => ({ created: [fx.requests[3]], skipped: [] }),
  save_profile: (a) => a.profile,
  sync_replies: () => [],
};

export function installMock() {
  mockWindows("main");
  mockIPC(
    (cmd, args) => {
      const h = handlers[cmd];
      if (!h) throw `mock: command ${cmd} is not available in the preview`;
      return h((args ?? {}) as Args);
    },
    { shouldMockEvents: true },
  );
}
