// Mock backend for the browser preview (`npm run preview:mock`). Answers the
// Tauri commands with the fictional fixtures; actions change the in-memory
// state so flows (send, set status) can be clicked through. Never bundled
// into the app: main.ts imports it only in the "mock" Vite mode.

import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import * as fx from "./fixtures";
import type { Controller, LeakState, Status } from "../lib/types";

type Args = Record<string, unknown>;

function find(id: unknown) {
  const r = [...fx.requests, ...fx.leakRequests].find((x) => x.id === id);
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
      .map((r) => ({ id: r.id, reference: r.reference, kind: r.kind, broker_name: fx.brokerOf(r.broker_id)?.name ?? r.broker_id, recipient: r.recipient! })),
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

  // Data leaks (all invented; see fixtures.ts).
  breach_list_info: () => fx.breachInfo,
  update_breach_list: () => {
    fx.breachInfo.fetched_at = new Date().toISOString();
    return fx.breachInfo.count;
  },
  list_leaks: (a) => fx.leakViews((a.profileId as string | null) ?? null),
  get_leak: (a) => fx.leakOps.view(a.id),
  check_leaks_by_domain: (a) => fx.leakOps.checkDomains(a.profileId as string, a.domains as string[]),
  scan_mailbox_leaks: () => ({ found: [], known: 1, unknown_breaches: [] }),
  check_leaks_hibp: () => ({ found: [], known: 2, unknown_breaches: [] }),
  set_hibp_key: (a) => {
    if (!a.consent) throw { code: "hibpConsent", kind: "policy", args: [], message: "agree first" };
    if (!/^[A-Za-z0-9]{16,64}$/.test(String(a.key).trim())) throw { code: "hibpKeyInvalid", kind: "invalid", args: [], message: "the HIBP API key is not valid" };
    fx.breachInfo.hibp_ready = true;
    return null;
  },
  remove_hibp_key: () => {
    fx.breachInfo.hibp_ready = false;
    return null;
  },
  set_leak_step: (a) => fx.leakOps.setStep(a.id, a.step as string, a.done as boolean),
  set_leak_state: (a) => fx.leakOps.setState(a.id, a.state as LeakState),
  confirm_leak: (a) => fx.leakOps.confirm(a.id),
  set_leak_controller: (a) => fx.leakOps.setController(a.id, a.controller as Controller),
  draft_leak_request: (a) => fx.leakOps.draftRequest(a.id),
  draft_leak_damages: (a) => {
    const r = find(fx.leakOps.view(a.id).leak.case_id);
    return { ...r, id: `${r.id}-damages`, kind: "leak_damages", status: "draft", parent_id: r.id };
  },
  leak_search_status: (a) => fx.leakSearch.status(a.profileId as string),
  open_leak_service: (a) => fx.leakSearch.open(a.profileId as string, a.service as string),
  pick_up_leak_results: (a) => fx.leakSearch.pickUp(a.profileId as string),
  leak_import_preview: (a) => fx.leakSearch.preview(a.text as string),
  import_leaks: (a) => fx.leakSearch.importLeaks(a.profileId as string, a.email as string, a.breaches as string[]),
  set_xon_consent: (a) => fx.leakSearch.setXon(a.consent as boolean),
  check_leaks_xon: () => fx.leakSearch.checkXon(),
  // Pwned Passwords: the preview knows only one leaked password.
  check_password: (a) => {
    if (!a.password) throw { code: "passwordEmpty", kind: "invalid", args: [], message: "enter a password to check" };
    return a.password === "password" ? 3 : 0;
  },
  draft_complaint: (a) => find(a.id),
  open_external: () => null,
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
