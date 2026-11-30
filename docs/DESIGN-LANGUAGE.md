# Design language

**Status: binding.** Every screen, component and animation in the desktop app follows this document. If you deviate, you need a written reason in the pull request. Source: four reference recordings from the maintainer (30 Nov 2026). They were analysed frame by frame, and colours were measured from the pixels. The recordings are third-party content and are not part of the repository.

| Ref | What it shows | What we take from it |
|---|---|---|
| **R1** Glass sidebar | Dark blue glass sidebar with a liquid active tab and a white context rail. It collapses to an icon rail with dock magnification. | Navigation, material, liquid motion |
| **R2** Dashboard kit (light) | Light, dense, calm operations dashboard: mono metadata, status pills, queue cards with keyboard hints, key–value detail views, step timeline, barcode sparklines, hatched "planned" areas | Information design, typography, components, light theme |
| **R3** Glass tab bars | Smoked glass bars with three active indicators: a glowing liquid arch, a spotlight cone, and a bubble that lifts out | Active indicators, glow |
| **R5** Chart cards (maintainer, 30 Nov 2026) | Black instrument cards with glowing smooth curves, dot matrices and 3D scatter/ridge charts; mono hero numbers with deltas and key–value rows under the chart | Insight charts on the dashboard (§6.8) |
| **R4** Glass verification card | Frosted card over a blurred backdrop, digit tiles that converge and merge into a success tick, ripple, and a blur cross-fade to the next state | Dialogs, success choreography, state transitions |

## 1. The synthesis (the one rule to remember)

> **A dark glass shell around calm, dense, editorial content.**
>
> **Navigation and overlays are glass** (R1, R3, R4). **Content is Mullion-style** (R2): flat paper cards, mono metadata, status pills. **State changes are liquid**: shapes morph, merge and flow. They never just appear.

- **Shell:** the sidebar, the icon rail, dialogs, toasts and floating bars. These are always dark glass, in light and dark mode alike, just as R2 puts a black rail on a light page.
- **Content:** the page, cards, tables and letters. Light mode uses R2's light greys. Dark mode uses the same structure on a deep navy page.
- **Theme:** follows the system (`prefers-color-scheme`). Both themes are first-class.
- **Brand:** the 404ME logo and the mono tagline `Person not found_` with a blinking cursor take the workspace slot at the top of the sidebar (R1's "Aurora / Climate workspace").

## 2. Colour tokens

These values were measured from the references, then adjusted where contrast required it (WCAG AA: text ≥ 4.5:1, UI graphics ≥ 3:1). Use only tokens; never hard-code a hex value in a component.

### 2.1 Shell glass (identical in both themes)

| Token | Value | Use |
|---|---|---|
| `--glass-top` | `#325a95` | Top of the sidebar gradient (measured) |
| `--glass-mid` | `#151e2d` | 45 % of the gradient (measured) |
| `--glass-bottom` | `#141620` | Bottom (measured) |
| `--glass-item` | `rgba(255,255,255,0.07)` | Nav item pill fill (measured `#334d7a` over blue) |
| `--glass-item-border` | `rgba(255,255,255,0.08)` | Item rim |
| `--glass-rim` | `rgba(255,255,255,0.14)` | 1 px outer rim of glass panels |
| `--glass-highlight` | `inset 0 1px 0 rgba(255,255,255,0.18)` | Top inner highlight |
| `--glass-text` | `#eef1f6` | Text on glass (6.1:1 at the lightest top) |
| `--glass-muted` | `#c9d3e3` | Secondary text on glass (4.6:1 at the top). `#a3adbd` is allowed only below the top third (7.4:1) |
| `--glass-label` | `#6f7a8c` (decorative) / `#a3adbd` (readable) | Section labels such as `PROJECTS` |
| `--pill` | `#ffffff` | Active tab and context rail (measured) |
| `--pill-ink` | `#101414` | Text on the pill (18.6:1) |
| `--rail-btn` | `#e9eaf6` | Buttons in the white context rail (measured) |
| `--rail-label` | `#6b7280` | Vertical rail label (4.8:1) |
| `--action-blue` | `#2a66d2` | The one primary action in the context rail (measured; white icon 5.3:1) |
| `--badge` | `#fcae66` | Count badge on nav items (measured; ink text 10:1) |
| `--glow` | `#9cfcde` | Active glow on glass: arch, spotlight, ring (measured) |
| `--glow-deep` | `#264b3d` | Bubble fill under the glow (measured) |
| `--space` | `#060912` | Backdrop behind glass, with a faint radial highlight (measured) |

### 2.2 Content, light (R2)

| Token | Value | Use |
|---|---|---|
| `--page` | `#d7d9dc` → `#e9ebee` (top) | Page background, a soft vertical gradient (measured `#d4d8dc`) |
| `--card` | `#f4f6f8` | Cards (measured) |
| `--card-raised` | `#ffffff` | Selected item, focused queue card |
| `--subtle` | `#e2e5e9` | Secondary panel, segmented-control track (measured) |
| `--line` | `rgba(16,20,20,0.08)` | Hairlines and separators |
| `--ink` | `#101414` | Text, primary button, black chips (measured) |
| `--muted` | `#52575d` | Secondary text: 6.7:1 on a card, 5.2:1 on the page |
| `--lime` | `#ccf04e` | **Needs you**, positive delta, attention count (measured); always with `--ink` text (14.3:1) |
| `--success` | `#30a860` | Done or verified: fills and icons only. Text on it is `--ink` (6.1:1), never white (3.05:1 ✗) |
| `--success-text` | `#0f7a3a` | Success as text (5.0:1) |
| `--danger` | `#c22a1e` | Failed or overdue: dot, text (5.3:1) |
| `--info` | `--ink` with an `i` icon | Callouts |

### 2.3 Content, dark

The structure is the same as light, on a navy page. Use `--page` `#0b0f17`, `--card` `#121823`, `--card-raised` `#18202d`, `--line` `rgba(255,255,255,0.07)`, `--ink` `#eef1f6`, `--muted` `#9aa3b2` (7.0:1), and `--danger` `#ff6b5e` (6.4:1). `--lime`, `--success` and `--glow` keep their values. The primary button is inverted: a white fill with ink text, as in R4.

### 2.4 Colour roles (strict)

1. **Lime** means "you need to act": a queue, a "Braucht dich" count, a status such as "Waiting on you", a positive change. Never use lime for decoration or for "done".
2. **Success green** means done, deleted or verified. Pair it with a tick icon.
3. **Danger red** means overdue, failed or rejected. Use it as a dot plus text, never as a large fill.
4. **Orange badge** is a count on a navigation item only.
5. **Blue** is the one primary action inside the glass context rail only.
6. **Mint glow** is the active indicator on glass only.
7. **Profile colours:** amber `#f6b34a`, green `#4acb92` and pink `#f177a3` (measured, in this order), then the validated chart order for more. These are dots next to profile names, as with R1's projects.
8. **Charts:** state swatches in content cards use the validated data-viz palette (`app/src/screens/Dashboard.svelte`). Insight instruments use the phase palette `--ph-*` (§6.8). Re-run the validator against the surface whenever a surface token changes.

## 3. Typography

- **Sans:** a geometric grotesque with a high x-height, bundled locally. The default is **Manrope** (variable, OFL) – chosen over Plus Jakarta Sans because it covers Cyrillic, which RU and BG need. Fonts come from the `@fontsource-variable` packages and are bundled by Vite into the app (`font-src 'self'`); no CDN, as the CSP forbids it.
- **Mono:** **JetBrains Mono** (OFL), with the slashed zero switched on (`font-feature-settings: "zero"`). R2 shows a slashed zero in `01 / 30`.
- **Mono is for metadata, never for prose:**
  - eyebrows and breadcrumbs (`404ME / FÄLLE`),
  - section labels (`WORKSPACE`, `LIVE`),
  - legends,
  - IDs (`404ME-YM35RR`),
  - durations, times and dates in tables,
  - counts,
  - keyboard hints,
  - vertical rail labels.
- **Headings use the sans.** This replaces the current mono headings.

| Role | Font | Size / weight / tracking | Example |
|---|---|---|---|
| Hero numeral | Sans | 56–72 px / **300** / −0.04em, `tabular-nums` | `29 %` progress, the `340` in R2 |
| Page title (h1) | Sans | 34 px / 500 / −0.03em, line-height 1.1 | "Approvals" in R2 |
| Detail title | Sans | 40 px / 500 / −0.03em | Case title |
| Card title (h2) | Sans | 17 px / 600 / −0.01em | "Runs today" |
| Body | Sans | 14 px / 400–500, line-height 1.5 | |
| Secondary | Sans | 13 px / 400, `--muted` | "4 waiting on you · 12 decided today" |
| Eyebrow / label | Mono | 11 px / 500 / **+0.12em**, UPPERCASE, `--muted` | `WHAT CHANGES` |
| Breadcrumb | Mono | 11 px / +0.08em, UPPERCASE | `FIELDNOTE / OVERVIEW` |
| Value (table) | Mono | 13 px / 500, right-aligned, `tabular-nums` | `99.4%`, `4.1 s` |
| ID chip | Mono | 11 px inside a 1 px outlined pill with an icon | `⊘ AR-214` |
| Vertical rail label | Sans | 11 px / 700 / +0.3em, UPPERCASE, rotated −90°, `--rail-label` | `HOME` |

Use separators with spacing (` · `) between metadata items, never commas or pipes.

## 4. Shape, spacing, elevation

- **Radius:** pill (`999px`) for buttons, chips, nav items and segmented controls. Cards are **20 px**. Glass panels (sidebar, dialog) are **28 px**. Tiles (digits, icon squares) are **12 px**. Inputs are 12 px.
- **Spacing:** a 4 px grid. Inside cards use 20–24 px, between cards 16 px, between page sections 32 px. R2 is dense: use table rows of 44 px and nav items of 36 px (R2) or 40 px (R1 glass).
- **Elevation (light):**
  - Cards: `0 1px 2px rgba(16,20,20,.04), 0 8px 24px rgba(16,20,20,.06)`.
  - Raised items (selected nav, focused queue card): `0 2px 8px rgba(16,20,20,.08)` plus `--card-raised`.
  - No hard borders. A hairline `--line` is allowed inside cards only.
- **Hatching:** diagonal stripes for planned, future or stale content, at 45°, 1 px lines, 6 px apart, `--line` colour. R2 uses them for future bars and stale queue cards. 404ME uses them for:
  - remaining deadline days,
  - future weeks in charts,
  - drafts not yet sent.

## 5. Material: glass recipe

```css
.glass {
  background: linear-gradient(180deg, var(--glass-top) 0%, var(--glass-mid) 45%, var(--glass-bottom) 100%);
  backdrop-filter: blur(24px) saturate(140%);
  border: 1px solid var(--glass-rim);
  box-shadow: var(--glass-highlight), 0 24px 60px rgba(0, 0, 0, 0.45);
  border-radius: 28px;
}
.glass-item { /* nav pill, R1 */
  background: var(--glass-item);
  border: 1px solid var(--glass-item-border);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.06);
  border-radius: 999px;
}
```

- **Dialogs and the onboarding card (R4)** use smoked glass with `rgba(36,29,26,.72)` → `rgba(20,20,24,.78)`, `blur(28px)`, the same rim, and radius 28 px. The page behind is dimmed with `rgba(6,9,18,.45)` and blurred by 8 px.
- **Fallback:** where `backdrop-filter` is unsupported, or under `prefers-reduced-transparency: reduce`, use the solid `--glass-mid`. Contrast must hold on the fallback.
- Glass is used **only** for the shell, dialogs, toasts, tooltips and floating bars. Content cards are never glass.

## 6. Components

### 6.1 Sidebar (R1), the signature element

- **Layout:**
  - A glass panel of 280 px, floating 12 px from the window edges, with radius 28 px.
  - On its right, a **white context rail** of 56 px, full height, with radius 28 px on its right corners.
- **Header:** logo in a round glass button (44 px), name `404ME`, mono tagline, and a collapse button `‹` (a round glass button with 28 px icon).
- **Search:** a glass pill with a magnifier, placeholder text and a `⌘K` kbd chip.
- **Nav items:** glass pills of 40 px with an icon, a label, and optionally a count badge (orange) or a chevron.
- **Active item (liquid tab):**
  - The active item becomes a **white pill that flows into the white rail**.
  - Its right side merges seamlessly with the rail. **Concave inverted corners** of 20 px radius sit above and below the join, so pill and rail read as one shape.
  - The glass panel above and below gets matching rounded notches.
  - The active text is `--pill-ink` with weight 600.
- **Context rail:**
  - Holds the actions of the current screen as 44 px rounded-square buttons (`--rail-btn`).
  - The single primary action at the top is blue.
  - At the bottom, the **screen name runs vertically** (rotated, letter-spaced, uppercase) and is `aria-hidden`.
- **Profiles section:**
  - A mono label `PROFILE` with a `+` button.
  - Rows with a colour dot, the name and a count of open cases. The selected row is a glass pill.
- **Footer:**
  - A **progress card**: a ring with the dashboard progress, "29 % · 2 von 7", and a small lime button "Fristen prüfen". This replaces R1's "Go Pro".
  - Then the local-only notice and the version in mono.
- **Hover:** a soft radial light (64 px, `rgba(255,255,255,.12)`) follows the pointer inside the hovered item.
- **Collapse (`⌘B`):**
  - The sidebar shrinks to a 72 px **icon rail**.
  - Items become 44 px glass circles. The active one is a **white circle with a small dot to its left**. Profile rows become coloured squares.
  - The progress card becomes the ring alone.
- **Tooltips** in the rail are glass pills with a kbd chip ("Erweitern ⌘B").
- **Dock magnification** (rail only): the hovered icon scales to 1.25, its neighbours to 1.12, and the next ones to 1.04, eased with the pointer.

### 6.2 Page header (R2)

- **Left:**
  - a mono breadcrumb (`404ME / FÄLLE`),
  - the h1,
  - a secondary line with counts separated by ` · ` ("21 Vorgänge · 18 brauchen dich").
- **Right:**
  - a **segmented control**: a pill track in `--subtle`, with the selected segment raised as a white pill,
  - a round icon button,
  - the **primary button**: a black pill with an icon and a label ("+ Anträge erstellen").

### 6.3 Buttons

| Kind | Look |
|---|---|
| Primary | Pill, `--ink` fill, white text 500, 36–40 px. Dark theme: white fill, ink text |
| Secondary | Pill, `--card-raised` fill, hairline, ink text, optional trailing `→` |
| Ghost | Text, ink, hover `--subtle` |
| Keyboard hint | Inside a button, a 20 px kbd chip on the right: mono 11 px, 1 px border at 30 % opacity. Use it on the primary and secondary actions of focused items: `Senden ⏎`, `Später Esc` (R2 "Approve ⏎ / Decline Esc") |
| In glass | White pill for confirm (R4), glass pill for secondary actions |

The button in progress keeps its size: a spinner plus "Wird gesendet …". On success it morphs to a `--success` fill with a tick ("Gesendet").

### 6.4 Status and chips

- **Status pill:** dot + text in a pill.
  - **Healthy / waiting:** a hairline outline and a hollow dot.
  - **Needs you:** a lime fill with ink text.
  - **Failed / overdue:** a red dot with ink text.
  - **Done:** a green tick with ink text.
- **Count:** mono, `--muted`, right-aligned. An attention count is a lime circle of 18 px.
- **ID chip:** a mono ID with an icon in an outlined pill.
- **Black chip:** a mono uppercase label in an ink pill. Used for a time marker on charts ("HEUTE"), as in R2's "NOW 11:02".
- **Delta chip:** a lime pill, mono, with an arrow (`↑ 20.4%`).

### 6.5 Cards and content patterns (R2)

- **KPI card:**
  - a hero numeral (weight 300), a delta chip, and one or two secondary lines,
  - a **key–value list**: label in sans on the left, value in mono on the right, rows separated by **dotted** hairlines.
- **Legend:** mono uppercase with small shape markers (filled dot, hollow dot, red dot, hatched square). It sits in the card header next to the title.
- **Barcode sparkline:**
  - A row of thin vertical bars, 2 px wide with a 2 px gap: past = ink, failed or overdue = red, future = hatched.
  - In 404ME it is the **deadline bar** of a case: one bar per day from sending to the deadline.
- **Inline alert row:** a dark 32 px icon square, the message, then a black pill action and a ghost action on the right.
- **Queue ("Braucht dich"):**
  - A stack of cards, each with a drag handle `⠿`, an ID chip, a time on the right (mono), a title (600) and a meta line.
  - The **focused card is raised and white** with its actions plus kbd hints. The others are flat; stale ones are hatched.
- **Detail view:**
  - top row: ID chip, status pill, relative time on the right (mono),
  - a **large title** with a one-line summary,
  - a **callout** with a left bar of 3 px, an info icon and two lines,
  - a mono label (`WAS PASSIERT`) above a key–value table with hairline rows,
  - a **step timeline**: dots on a vertical line, the step name, a meta line, the duration or date on the right in mono. The failed step has a red dot and a red mono value; skipped steps have a hatched square marker.
- **Tables:**
  - The header is mono uppercase and muted. Rows are 44 px with hairline separators and no zebra stripes.
  - The first column has the title (500) and a mono meta line below (`stripe → netsuite` style, so in 404ME: `datenschutz@… · E-Mail`).
- **Tabs with counts:** a label plus a small muted count (`Aktiv 18`). The active tab has a 2 px ink underline that **slides** between tabs.

### 6.6 Active indicators on glass (R3)

Use exactly one style per component:

- **Spotlight:** a 3 px mint strip on the top edge above the active icon, plus a light cone (a mint gradient at 35 % → 0) falling onto the icon. Used for horizontal glass bars (the form-assistant toolbar).
- **Liquid arch:** the bar outline rises in a smooth arch around the active item and glows mint (2 px stroke, 12 px blur glow), with a 4 px mint dot under the label.
- **Bubble:** the active item lifts out as a circle (`--glow-deep` fill, mint rim) above the bar. The bar has a gooey concave notch beneath it.
- **Sidebar:** the white liquid tab (6.1) is the indicator. The glow styles are not used there.

### 6.7 Dialogs, verification and success (R4)

- **Dialog layout:**
  - A centred smoked-glass card, 440–520 px wide.
  - A round glass icon badge of 64 px at the top with a thin **orbit arc** (a spinning ring while busy).
  - A title of 22 px / 600, centred, then a muted explanation.
  - Inline data in a glass chip (a masked email: `er•••a@example.org`).
- **Actions:** full-width pills: white = confirm, glass = secondary. Below them, a muted helper line with a small circular countdown ring ("Erneut senden in 0:23").
- **Inputs inside glass:** tiles of 56 px, radius 12 px, glass fill. The focused tile gets a mint ring, an error tile a red ring and a 6 px horizontal shake.
- **Success choreography:** use it for "Antrag versendet", "Profil angelegt" and "Akte exportiert".
  1. The content contracts to the centre and merges into one success tile, with a slight tilt that settles on a spring.
  2. The tick pops in.
  3. A ripple ring expands and fades.
  4. The confirm button morphs to green "Erledigt".
  5. The card cross-fades with blur to the result state: a large green circle, a title ("Versendet") and a summary list in glass rows.

### 6.8 Insight instruments (R5)

Charts that explain the course of the cases live on **instrument cards**: the one place where content may be dark, glow and use gradients. Reason: the maintainer's chart references (R5) and the request for "many useful insights, good-looking, not flooded" (30 Nov 2026).

- **Card:** `--inst` (`#0d1118`) in **both** themes, radius 20 px, a 1 px `--inst-line` rim, a faint mint radial light in the top right. Text `--inst-ink`, secondary `--inst-muted` (7.4:1). Under reduced transparency or forced colours the light is dropped.
- **Layout:** mono eyebrow in `--glow`, h2 title, one muted line; then the chart; then at most **three hero numbers** (mono, 34 px / 400) with a small delta and a mono sub-line; then at most **three key–value rows**. Nothing more – a card answers one question.
- **Phase palette** (validated against `--inst`, dataviz validator, 30 Nov 2026):

| Token | Value | Phase |
|---|---|---|
| `--ph-found` | `#1f7a6b` | Found / drafted |
| `--ph-requested` | `#2fae94` | Request sent |
| `--ph-answered` | `#66d9bc` | Answered |
| `--ph-done` | `#a6fde2` | Removed / no data |
| `--ph-stuck` | `#e0703f` | Stuck (overdue, rejected, complaint) |
| `--ph-refound` | `#8a7cf0` | Back again |

  The first four form an **ordinal ramp** (one hue, rising lightness: passes the ordinal check). Stuck and back-again are exceptions in their own hues; every pair is ≥ 9.3 ΔE apart under colour-vision deficiency. Dot size is a second channel (found smallest, removed largest).
- **Marks:** 2 px lines with a soft glow (blur 3 px), monotone smooth curves (never overshooting the data), fills fading from 55 % to 6 % opacity. Dots ≥ 3 px radius. The current week glows; future is never drawn.
- **3D:** only where three real axes exist (time × kind × duration). Light perspective (pitch ≈ 29°), grid walls in faint mint, drop lines to the floor, hollow points for "no answer yet", a dashed plane for a legal deadline. It turns by dragging or with ← →, never on its own.
- **Interaction:** crosshair or nearest-point tooltip as a smoked-glass card; arrow keys for the flow chart; row names open the case.
- **Motion:** lines draw in over 900 ms, dots pop in staggered by 14 ms (`--ease-spring`). Reduced motion: a 120 ms fade.
- **Accessibility:** every instrument has a table view and a text summary for screen readers; colour is never the only signal.

## 7. Motion

Motion is **liquid and physical**: shapes stretch, merge and settle. They never pop or slide rigidly. The timings below were measured at 60 fps in the references.

| Token | Value | Use |
|---|---|---|
| `--ease-out` | `cubic-bezier(0.32, 0.72, 0, 1)` | Default for moves and morphs |
| `--ease-spring` | `cubic-bezier(0.34, 1.56, 0.64, 1)` | Pops, tilt settling, magnification |
| `--ease-in-out` | `cubic-bezier(0.65, 0, 0.35, 1)` | Cross-fades |
| `--t-fast` | 120 ms | Hover, press, magnification |
| `--t-base` | 200 ms | Liquid tab, segment and tab underline (R1 measured 150–200 ms) |
| `--t-slow` | 320 ms | Spotlight travel (R3 measured 200–300 ms), collapse and expand |
| `--t-story` | 1.4–1.8 s | Success choreography in total (R4 measured ~1.5 s) |

- **Liquid tab (R1):**
  - The white pill **morphs** from the old item to the new one in 200 ms. Pill and notches move together as one shape: the old position thins out while the new one swells. Don't fade it.
  - Implement it with an SVG path or with one absolutely positioned shape whose `top` and `height` are animated, never by toggling a background per item.
- **Context-rail swap:** the old actions fade out with `blur(4px)`. The new ones come in **staggered by 40 ms** each: opacity 0→1, blur 4→0, y 4→0, 180 ms.
- **Collapse and expand:** width over 320 ms `--ease-out`. Labels fade in the first 120 ms (collapse) or the last 120 ms (expand). The icons stay in place.
- **Spotlight (R3):** the strip and cone slide to the new item in 320 ms with `--ease-out`, and the cone briefly stretches while moving.
- **Hover glow:** the radial light follows the pointer within 120 ms.
- **Press:** scale 0.97, 120 ms.
- **Numbers:** KPI numerals count up over 600 ms on first render and after changes.
- **Lists:** new rows enter with a 6 px rise and a fade, staggered 30 ms, at most 8 rows.
- **Reduced motion** (`prefers-reduced-motion: reduce`):
  - every morph, stagger, magnification and choreography becomes a 120 ms opacity cross-fade,
  - spinners stay, but slow down,
  - the orbit arc and countdown ring keep showing progress, without rotation.

## 8. Icons

Line icons with a 1.75 px stroke, rounded caps and joins, on a 20 px grid (24 px in rail circles). Use **Lucide** (ISC), bundled as inline SVG with no runtime fetch. Icons inside a nav pill are `--glass-text`, inside a white pill `--pill-ink`. Badges sit as 8 px dots at the icon's top right (R1, R3).

## 9. Accessibility guardrails (non-negotiable)

- **Contrast:** every text/background pair in §2 is checked. Text on glass must pass on the **lightest** part of the gradient and on the solid fallback.
- **Focus:** a 2 px ring with a 2 px offset. On glass the ring is white with an outer ink halo, so it is visible on both glass and pill. Focus is never hidden by a morph.
- **Decorative elements:** the liquid shapes, glows, rail label, hatching and ripple are `aria-hidden`. State is always in text: the active item has `aria-current`, status pills contain words.
- **Colour:** never the only signal. Every status has a dot shape or icon **and** a word.
- **Keyboard:**
  - `⌘B` toggles the sidebar and `⌘K` focuses search.
  - `⌘1–6` switches screens; this is unchanged.
  - Shown kbd hints must actually work.
- **Transparency:** glass respects `prefers-reduced-transparency` and forced colours. Under forced colours, glass becomes `Canvas` with a `CanvasText` border.
- **Motion:** reduced motion as in §7. Nothing flashes more than 3 times per second.
- **Process:** the B6 protocol in [ACCESSIBILITY.md](ACCESSIBILITY.md) applies to the new design unchanged.

## 10. Mapping to 404ME

| Screen | Pattern |
|---|---|
| Sidebar | §6.1, with Dashboard, Fälle, Katalog, Profile, Einstellungen and Hilfe. Profiles are listed as coloured rows. The progress card is in the footer |
| Dashboard | Header (§6.2) with the time segments "4 Wochen · 3 Monate · Alles". KPI card: progress as a hero numeral, a lime delta, and a key–value list of states. Three instruments (§6.8): flow, status heatmap, response space. "Braucht dich" queue. Broker table with status pills. Chronicle as a step timeline |
| Fälle | Table (§6.5) with a deadline barcode per case, tabs with counts (Entwürfe, Offen, Braucht dich, Erledigt) and the primary button "Alle Entwürfe senden ⏎" |
| Case | Detail view: ID chip, status pill and time; big broker name; the unreviewed-template notice as a callout; a key–value table (An, Kanal, Frist); the letter in a card; events as a step timeline; actions in the context rail (blue = next step) |
| Katalog | Table with category tabs and counts. "Anträge erstellen" as the primary button with a kbd hint |
| Profile, Einstellungen | Cards with key–value rows. Forms use 12 px radius inputs on `--card-raised` |
| Dialogs (send, status, found again) | §6.7. The success choreography follows sending and creating |
| Onboarding | Glass cards (§6.7) over the space backdrop, with the step indicator as a spotlight bar (§6.6) |
| Form-assistant toolbar | A floating glass bar with the spotlight indicator |
| Toasts | Glass pills at the bottom right with an icon and text. Success has a green tick and danger a red dot |

## 11. Do and don't

- **Do:**
  - Show state with shape changes (merge, morph, lift).
  - Keep the content calm and dense.
  - Put every ID, number and date in mono.
  - Say "who needs to act" in lime.
- **Don't:**
  - Use glass for content cards.
  - Rotate 3D charts automatically or add a third axis without a real third variable.
  - Use gradients on content (exception: instrument cards, §6.8).
  - Put more than one primary button per view, or more than one accent colour in one component.
  - Write prose in mono.
  - Use emoji in the UI.
  - Animate layout without a reduced-motion path.
  - Load fonts or icons from the network.
  - Copy the reference brands (names, logos, sample texts).

## 12. Definition of done for any UI change

1. Only tokens from §2 are used. `npm run build` has 0 warnings.
2. Light and dark mode, reduced motion, reduced transparency and forced colours have been checked visually; screenshots go in the PR.
3. Contrast pairs have been checked for any new combination.
4. Keyboard path and focus are visible on glass and on the pill.
5. The data-viz validator is green if chart surfaces changed.
6. Every motion has the timing and easing from §7.
