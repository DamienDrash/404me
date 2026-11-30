// Lightweight i18n: reactive locale (Svelte 5 runes), `t(key, params)` with
// `{name}` interpolation and plural forms, fallback locale → en → de → key.
//
// Locale files live in src/locales/<code>.json (nested objects). A leaf is
// either a string or a plural object such as {"one": "…", "other": "…"} whose
// keys are Intl.PluralRules categories; pass `count` in params to select one.
// To add a language: add the JSON file, add it to LOCALES below, and run
// `npm run check:i18n`.

export const LOCALES = [
  { code: "de", name: "Deutsch" },
  { code: "en", name: "English" },
  { code: "fr", name: "Français" },
  { code: "es", name: "Español" },
  { code: "it", name: "Italiano" },
  { code: "ru", name: "Русский" },
  { code: "bg", name: "Български" },
  { code: "tr", name: "Türkçe" },
] as const;

export type Locale = (typeof LOCALES)[number]["code"];

const CODES = LOCALES.map((l) => l.code) as readonly string[];
const STORAGE_KEY = "404me.locale";

export function isLocale(v: unknown): v is Locale {
  return typeof v === "string" && CODES.includes(v);
}

/** Native name of a locale ("Deutsch", "Français", …). */
export function localeName(code: string | null | undefined): string {
  return LOCALES.find((l) => l.code === code)?.name ?? code ?? "";
}

type Plural = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };
type Leaf = string | Plural;
type Tree = { [k: string]: Tree | Leaf };

const PLURAL_KEYS = new Set(["zero", "one", "two", "few", "many", "other"]);

function isPlural(v: unknown): v is Plural {
  if (!v || typeof v !== "object") return false;
  const keys = Object.keys(v);
  return keys.includes("other") && keys.every((k) => PLURAL_KEYS.has(k) && typeof (v as Tree)[k] === "string");
}

function flatten(tree: Tree, prefix = "", out: Map<string, Leaf> = new Map()): Map<string, Leaf> {
  for (const [k, v] of Object.entries(tree)) {
    const key = prefix ? `${prefix}.${k}` : k;
    if (typeof v === "string" || isPlural(v)) out.set(key, v);
    else flatten(v as Tree, key, out);
  }
  return out;
}

const files = import.meta.glob<Tree>("../locales/*.json", { eager: true, import: "default" });
const dictionaries = new Map<string, Map<string, Leaf>>();
for (const [path, tree] of Object.entries(files)) {
  const code = path.split("/").pop()!.replace(/\.json$/, "");
  dictionaries.set(code, flatten(tree));
}

/** Map a BCP 47 tag (navigator.language) to one of our locales, else English. */
export function matchLocale(tag: string | null | undefined): Locale {
  const base = (tag ?? "").toLowerCase().split(/[-_]/)[0];
  return isLocale(base) ? base : "en";
}

function initialLocale(): Locale {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (isLocale(saved)) return saved;
  } catch {
    // Storage unavailable: fall back to the system language.
  }
  const langs = typeof navigator !== "undefined" ? (navigator.languages ?? [navigator.language]) : [];
  for (const l of langs) {
    const base = (l ?? "").toLowerCase().split(/[-_]/)[0];
    if (isLocale(base)) return base;
  }
  return "en";
}

class I18n {
  locale = $state<Locale>(initialLocale());

  constructor() {
    this.applyHtmlLang();
  }

  set(code: Locale) {
    this.locale = code;
    try {
      localStorage.setItem(STORAGE_KEY, code);
    } catch {
      // Not persisted; the choice still applies for this session.
    }
    this.applyHtmlLang();
  }

  private applyHtmlLang() {
    if (typeof document !== "undefined") document.documentElement.lang = this.locale;
  }
}

export const i18n = new I18n();

const pluralRules = new Map<string, Intl.PluralRules>();
const numberFmt = new Map<string, Intl.NumberFormat>();

function plural(locale: string, n: number): Intl.LDMLPluralRule {
  let r = pluralRules.get(locale);
  if (!r) pluralRules.set(locale, (r = new Intl.PluralRules(locale)));
  return r.select(n);
}

/** Format a number for the current locale. */
export function fmtNumber(n: number): string {
  const loc = i18n.locale;
  let f = numberFmt.get(loc);
  if (!f) numberFmt.set(loc, (f = new Intl.NumberFormat(loc)));
  return f.format(n);
}

export type Params = Record<string, string | number | null | undefined>;

function lookup(key: string): { leaf: Leaf; locale: string } | null {
  for (const loc of [i18n.locale, "en", "de"]) {
    const leaf = dictionaries.get(loc)?.get(key);
    if (leaf !== undefined && leaf !== "") return { leaf, locale: loc };
  }
  return null;
}

/** Translate `key` for the current locale. Reactive inside templates and $derived. */
export function t(key: string, params?: Params): string {
  const found = lookup(key);
  if (!found) return key;
  let text: string;
  if (typeof found.leaf === "string") {
    text = found.leaf;
  } else {
    const n = Number(params?.count ?? 0);
    const cat = plural(found.locale, n);
    text = found.leaf[cat] ?? found.leaf.other;
  }
  if (!params) return text;
  return text.replace(/\{(\w+)\}/g, (m, name: string) => {
    const v = params[name];
    if (v === undefined || v === null) return m;
    return typeof v === "number" ? fmtNumber(v) : v;
  });
}

/** True if `key` exists in any dictionary in the fallback chain. */
export function has(key: string): boolean {
  return lookup(key) !== null;
}
