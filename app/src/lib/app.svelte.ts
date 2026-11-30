// Global UI state (Svelte 5 runes).

import { api, errorText } from "./api";
import { localizeError } from "./format";
import type { AppStatus, Notices, Profile } from "./types";

export type Route =
  | { name: "dashboard" }
  | { name: "overview" }
  | { name: "catalog" }
  | { name: "case"; id: string }
  | { name: "form"; id: string }
  | { name: "profiles" }
  | { name: "settings" }
  | { name: "help" };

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
    this.toast(localizeError(errorText(e)), "error");
  }

  async refreshStatus() {
    this.status = await api.appStatus();
    if (this.status.initialized) {
      this.profiles = await api.listProfiles();
      this.notices = await api.getNotices();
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
