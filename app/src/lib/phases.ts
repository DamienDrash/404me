// Phases of the removal process and the insights derived from them (R5 instruments).
// Colours are tokens in app.css (--ph-*), validated against the instrument surface.

import type { BrokerTrack, Phase } from "./types";

/** Display order: the progress ramp first, the two exceptions last. */
export const PHASES: Phase[] = ["found", "requested", "answered", "done", "stuck", "refound"];

/** Stacking order for the flow chart: done at the bottom, open work on top. */
export const FLOW_ORDER: Phase[] = ["done", "answered", "requested", "found", "stuck", "refound"];

/** Dot radius factor per phase (secondary encoding next to colour). */
export const PHASE_SIZE: Record<Phase, number> = {
  found: 0.42,
  requested: 0.58,
  answered: 0.76,
  done: 1,
  stuck: 0.82,
  refound: 0.82,
};

export const phaseVar = (p: Phase) => `var(--ph-${p})`;

const DAY = 86_400_000;
export const daysBetween = (a: string, b: string | number) =>
  Math.max(0, Math.round(((typeof b === "number" ? b : new Date(b).getTime()) - new Date(a).getTime()) / DAY));

/** Count per phase for one week index. */
export function phaseCounts(tracks: BrokerTrack[], week: number): Record<Phase, number> {
  const c: Record<Phase, number> = { found: 0, requested: 0, answered: 0, stuck: 0, done: 0, refound: 0 };
  for (const t of tracks) {
    const p = t.phases[week];
    if (p) c[p]++;
  }
  return c;
}

/** Axis labels 0, middle, top. Each value once: with one broker (top 1) the
 * middle rounds to 1 too, and a keyed {#each} throws on duplicates. */
export const axisTicks = (yMax: number) => [...new Set([0, Math.round(yMax / 2), yMax])];

export interface ResponseStats {
  /** Median days from sending to the first reply, over answered requests. */
  median: number | null;
  fastest: { name: string; days: number } | null;
  /** Longest wait of a request still without any reply. */
  longestWait: { name: string; days: number } | null;
  answered: number;
  waiting: number;
}

export function responseStats(tracks: BrokerTrack[], now: number): ResponseStats {
  const answered = tracks
    .filter((t) => t.sent_at && t.replied_at)
    .map((t) => ({ name: t.broker_name, days: daysBetween(t.sent_at!, t.replied_at!) }))
    .sort((a, b) => a.days - b.days);
  const waiting = tracks
    .filter((t) => t.sent_at && !t.replied_at && !t.done_at)
    .map((t) => ({ name: t.broker_name, days: daysBetween(t.sent_at!, now) }))
    .sort((a, b) => b.days - a.days);
  const mid = answered.length >> 1;
  const median =
    answered.length === 0 ? null
    : answered.length % 2 ? answered[mid].days
    : Math.round((answered[mid - 1].days + answered[mid].days) / 2);
  return {
    median,
    fastest: answered[0] ?? null,
    longestWait: waiting[0] ?? null,
    answered: answered.length,
    waiting: waiting.length,
  };
}

/** Smooth path through points (monotone cubic, so curves never overshoot the data). */
export function smoothPath(pts: [number, number][]): string {
  const n = pts.length;
  if (n === 0) return "";
  if (n === 1) return `M${pts[0][0]},${pts[0][1]}`;
  const dx: number[] = [];
  const m: number[] = [];
  for (let i = 0; i < n - 1; i++) {
    dx.push(pts[i + 1][0] - pts[i][0]);
    m.push((pts[i + 1][1] - pts[i][1]) / (dx[i] || 1));
  }
  const tan: number[] = [m[0]];
  for (let i = 1; i < n - 1; i++) tan.push(m[i - 1] * m[i] <= 0 ? 0 : (m[i - 1] + m[i]) / 2);
  tan.push(m[n - 2]);
  for (let i = 0; i < n - 1; i++) {
    if (m[i] === 0) {
      tan[i] = 0;
      tan[i + 1] = 0;
      continue;
    }
    const a = tan[i] / m[i];
    const b = tan[i + 1] / m[i];
    const h = a * a + b * b;
    if (h > 9) {
      const s = 3 / Math.sqrt(h);
      tan[i] = s * a * m[i];
      tan[i + 1] = s * b * m[i];
    }
  }
  let d = `M${pts[0][0]},${pts[0][1]}`;
  for (let i = 0; i < n - 1; i++) {
    const h = dx[i] / 3;
    d += ` C${pts[i][0] + h},${pts[i][1] + tan[i] * h} ${pts[i + 1][0] - h},${pts[i + 1][1] - tan[i + 1] * h} ${pts[i + 1][0]},${pts[i + 1][1]}`;
  }
  return d;
}
