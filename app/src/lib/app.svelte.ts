// Global UI state (Svelte 5 runes).

import { api } from "./api";
import { localizeError } from "./format";
import type { Component } from "svelte";
import type { AppStatus, Notices, Profile, Totals } from "./types";

export type Route =
  | { name: "dashboard" }
  | { name: "overview" }
  | { name: "catalog" }
  | { name: "leaks"; id?: string }
  | { name: "case"; id: string }
  | { name: "form"; id: string }
  | { name: "profiles" }
  | { name: "settings" }
  | { name: "help" };

/** One action in the white context rail (docs/DESIGN-LANGUAGE.md §6.1). */
export interface RailAction {
  id: string;
  label: string;
  icon: Component;
  run: () => void;
  /** The one blue main action of the screen (at most one). */
  primary?: boolean;
  disabled?: boolean;
}

export interface Toast {
  id: number;
  text: string;
  kind: "info" | "error";
}

class AppState {
  route = $state<Route>({ name: "dashboard" });
  status = $state<AppStatus | null>(null);
  profiles = $state<Profile[]>([]);
  notices = $state<Notices | null>(null);
  toasts = $state<Toast[]>([]);
  /** Actions of the current screen, shown in the context rail. */
  rail = $state<RailAction[]>([]);
  /** Dashboard totals for the progress card in the sidebar. */
  totals = $state<Totals | null>(null);
  /** Open-case counts per profile id (sidebar). */
  openByProfile = $state<Record<string, number>>({});
  /** Search text handed from the sidebar search to the cases screen. */
  caseQuery = $state("");
  /** Set when onboarding finished in this session (skip the mail step afterwards). */
  onboardingDone = $state(false);
  private nextToast = 1;

  get noticeCount(): number {
    const n = this.notices;
    return n ? n.reminders.length + n.complaints.length + n.authority_silent.length + (n.recheck?.length ?? 0) : 0;
  }

  go(route: Route) {
    this.route = route;
    // Move focus to the new screen's heading for keyboard and screen-reader users.
    queueMicrotask(() => requestAnimationFrame(() => document.querySelector<HTMLElement>("main h1")?.focus()));
  }

  toast(text: string, kind: "info" | "error" = "info") {
    const id = this.nextToast++;
    this.toasts = [...this.toasts, { id, text, kind }];
    setTimeout(() => this.dismiss(id), kind === "error" ? 9000 : 4500);
  }

  dismiss(id: number) {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }

  error(e: unknown) {
    this.toast(localizeError(e), "error");
  }

  async refreshStatus() {
    this.status = await api.appStatus();
    if (this.status.initialized) {
      this.profiles = await api.listProfiles();
      this.notices = await api.getNotices();
    }
  }

  /** Progress for the sidebar card; cheap, local only. */
  async refreshProgress() {
    if (!this.status?.initialized) return;
    try {
      const d = await api.getDashboard(null);
      this.totals = d.totals;
      const open: Record<string, number> = {};
      for (const r of d.brokers) {
        if (r.contacted && r.state !== "removed" && r.state !== "not_listed") open[r.profile_id] = (open[r.profile_id] ?? 0) + 1;
      }
      this.openByProfile = open;
    } catch {
      // The card simply stays empty; the dashboard reports errors itself.
    }
  }

  async refreshProfiles() {
    this.profiles = await api.listProfiles();
  }

  profileName(id: string): string {
    return this.profiles.find((p) => p.id === id)?.full_name ?? "–";
  }
}

export const app = new AppState();

/**
 * Register the context-rail actions of a screen while it is shown.
 * Call at component init; the function is re-run when its state changes.
 */
export function useRail(actions: () => RailAction[]) {
  $effect(() => {
    app.rail = actions();
    return () => {
      app.rail = [];
    };
  });
}

/** Run an action, report errors as toast. Returns the result or undefined. */
export async function attempt<T>(fn: () => Promise<T>, success?: string): Promise<T | undefined> {
  try {
    const r = await fn();
    if (success) app.toast(success);
    return r;
  } catch (e) {
    app.error(e);
    return undefined;
  }
}
