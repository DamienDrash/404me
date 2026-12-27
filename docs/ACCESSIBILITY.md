# Accessibility

404ME should be usable with the keyboard only, with a screen reader, with high contrast and with reduced motion. This document lists what is built in and the test protocol for release criterion **B6** (screen reader test with VoiceOver and NVDA).

## Built in

| Area | Implementation | Where |
|---|---|---|
| Language | `<html lang>` follows the chosen interface language | `app/src/lib/i18n.svelte.ts` |
| Skip link | "Skip to content" as first focusable element | `app/src/App.svelte` |
| Landmarks | `nav` with label, `main`, one `h1` per screen | `App.svelte`, `app/src/screens/*` |
| Screen change | Focus moves to the new screen's `h1`, so it is announced | `App.svelte` |
| Current page | `aria-current="page"` in the navigation | `App.svelte` |
| Shortcuts | `Ctrl`/`⌘` + `1`–`6` for the main screens, `⌘B` collapses the sidebar, `⌘K` focuses the case search; every shown key hint works | `app/src/components/Sidebar.svelte` |
| Glass | Focus ring white with a dark halo on glass; solid fallback under `prefers-reduced-transparency` and forced colours; decorative shapes (liquid tab, rail label, ripple) are `aria-hidden` | `app.css`, `Sidebar.svelte` |
| Dialogs | Native `<dialog>` with `showModal()`: focus trap, `Esc`, inert background | `app/src/components/Modal.svelte` |
| Messages | Toasts and results in live regions (`role="status"` / `aria-live`) | `app/src/components/Toasts.svelte`, screens |
| Focus | Visible `:focus-visible` ring on all controls | `app/src/app.css` |
| Colour | States always as text plus a colour swatch; chart palette checked for colour-vision deficiency and contrast in light and dark mode | `app/src/screens/Dashboard.svelte` |
| Chart | Table alternative ("Show as table"); tooltip reachable by keyboard | `Dashboard.svelte` |
| High contrast | Swatches and badges keep a visible border under `forced-colors` | `app.css` |
| Motion | Under `prefers-reduced-motion` every morph, stagger and the success animation become a short fade; no dock magnification; blinking cursor off | `app.css`, components |
| Build check | `svelte-check --fail-on-warnings` fails the build on any a11y warning | `app/package.json`, CI |

### Automated and keyboard check (2026-11-30)

Run in the browser preview (`npm run preview:mock`) at 1280×860 and 900×800:

- **axe-core 4**: 0 violations on Dashboard, Cases, Catalog, Profiles, Settings, Help, a case view and the "Reply received" dialog, in light and in dark mode. (Fixed on the way: the four search landmarks now have distinct names.)
- **Keyboard**: Tab starts with "Skip to content", then sidebar, context rail and content in reading order; every focused control shows the focus ring. `⌘1`–`⌘7` switch screens, `⌘B` collapses the sidebar, `⌘K` focuses the search, `Esc` closes dialogs and returns focus.
- **Media queries present**: `forced-colors`, `prefers-reduced-motion`, `prefers-reduced-transparency`, print. Their visual effect still needs a look on a real system setting (the preview browser cannot emulate them).
- Not covered: screen readers (B6 below) and real operating-system contrast settings.

### Accessibility tree of the installed app (2026-11-30)

The macOS app from the release dry run (WKWebView), read through the macOS accessibility API on the first-run screen: the step list is a named group with the current step marked (`aria-current="step"`), headings have levels 1 and 2, the promises are a list, and the language pop-up, the checkbox and the "Set up" button all carry their visible labels. Fixed on the way: the blinking cursor after "Person not found" was read out as "underscore" – it is now decoration without alt text. This is a structure check, not a screen reader test; B6 below still needs a person using VoiceOver and NVDA.

### VoiceOver run (2026-12-02)

macOS 27, VoiceOver (German), the app built from `main` (WKWebView), a fresh test database (no real data). Speech muted; every announcement read through VoiceOver's AppleScript interface (`content of last phrase`). Steps from the protocol below:

| Step | Result |
|---|---|
| 1 Start | Pass: "404ME window, web content"; the first heading of each screen is announced. |
| 2 Skip link | **Problem (medium), fixed:** "Skip to content" did not move focus in WebKit, because `<main>` was not focusable. `<main>` now has `tabindex="-1"`; after the fix the next `Tab` lands in the content. |
| 3 Navigation | Pass: seven entries, the current one announced as "current page"; `⌘2` announces "Cases, heading level 1". |
| 4 Onboarding | Labels and errors pass ("Fill out this field" is announced in a popover). The step list announces "current step". **Problem (medium), fixed:** a step change did not move focus, so the new step was not announced; it now moves focus to the step's heading. |
| 5 Catalog | Pass: category tabs with counts, search, channel filter, profile choice, row checkboxes with broker names; the result dialog "Requests created, 1 draft" is announced. |
| 6 Case | Pass: the unreviewed-template notice comes before the letter, letter readable, status dialog traps focus, `Esc` closes it and focus returns to its button. **Problem (medium), fixed:** opening a case did not announce it, because its heading appears only after loading; focus now waits up to one second for the heading. |
| 7 Dashboard | Pass: progress as term and number pairs, "Needs you" list, broker table with column headers and state as text, filter and search. The chart needs two weeks of data, so "Show as table" could not be tried on a fresh database (checked with axe earlier). |
| 8 Settings | Pass: language change announces the new label ("App language"), `<html lang>` follows (code); re-check interval saved. **Problem (medium), fixed:** the people-search switches were called only "off"; they are now named after the site. |
| 9 Toasts | Pass: "Saved." and "Error: enter 1 to 24 months." announced, focus stays. |

Low, left open: empty required fields are announced as "invalid data" before anything is typed (WebKit marks them `:invalid`); date fields announce their parts ("day stepper") without the label (WebKit); the native validation message is in the system language ("Fill out this field"); the bullet of each promise is read as its own item; after the "Requests created" dialog closes, focus goes to the web area, because its button is disabled again. None of them is severity "high".

### VoiceOver run (2026-12-27, 1.0.0-rc.2)

macOS 27, VoiceOver (German), the published, signed `404ME_1.0.0-rc.2_macOS-signed.dmg`, a fresh test database with invented data. Speech muted, announcements read as in the run of 2026-12-02. Nothing was sent.

| Step | Result |
|---|---|
| 1 Start | Pass: the web content is announced; `Tab` reaches the language list, the checkbox and "Set up". |
| 2 Skip link | Pass: focus moves to the main area, the next `Tab` lands in the content. |
| 3 Navigation | Pass: seven entries, the current one as "current page"; `⌘1` to `⌘7` announce each screen's heading. |
| 4 Onboarding | Pass: labels, the error "Fill out this field", and each step change (fix of 2026-12-02 confirmed). |
| 5 Catalog | Pass: categories with counts, filters, profile, broker checkboxes, "Requests created" dialog. |
| 6 Case | Pass: opening a case announces it (fix confirmed); notice before the letter; the complete letter is available to VoiceOver; the dialog keeps focus, `Esc` returns it to its button. |
| 7 Dashboard | **Problem (high), fixed after rc.2:** with one case sent on an earlier week the dashboard stayed on "loading", for every user, not only with a screen reader. With two cases: pass, the chart announces each week with its numbers, "Show as table" and the broker table work. |
| 8 Settings | Pass: language change announces the new label; re-check interval saved; people-search switches carry the site's name. |
| 9 Toasts | Pass: success and error announced without moving focus. |
| 10 Zoom | Pass at about 200 % on dashboard and catalog. High contrast (Windows) not run. |

Low, left open: every "Details" button in the catalog has the same name, without the broker; the "Requests created" dialog announces its title but not the number of drafts, which is the next item; a second toast repeats the first one while both are visible. The low findings of 2026-12-02 remain (for example "invalid data" on empty required fields).

### NVDA run (2026-12-02)

Windows 11 on ARM (UTM VM), NVDA 2026.3.2 portable, the installed 1.0.0-alpha.1 (WebView2), English UI, a fresh test database. Speech read from NVDA's log (level "input/output"), keys sent by a small script in the user session.

| Step | Result |
|---|---|
| 1 Start | Pass: window title and the first heading are announced. |
| 2 Skip link | Pass: WebView2 moves focus to `<main>` (already in alpha.1). |
| 3 Navigation | Pass: entries announced, the current one as "current page"; `Ctrl+2` opens Cases. |
| 4 Onboarding | Labels and the error "Please fill out this field" pass. The step change is not announced in alpha.1; fixed in this branch (VoiceOver step 4), to be re-checked on Windows with the first beta. |
| 5 Catalog | Pass: filters, profile choice, the "Requests created" dialog is read in full. |
| 6 Case | Pass: notice before the letter, letter readable; the "Mark as sent" dialog traps focus, `Esc` closes it, focus returns. Opening a case is not announced in alpha.1; fixed in this branch (VoiceOver step 6). |
| 7 Dashboard | Pass: headings, progress figures, broker table by rows and columns. |
| 8 Settings | Pass: language change takes effect on the labels; re-check interval saved. |
| 9 Toasts | Pass: "Saved." and "Error: Please enter 1 to 24 months." announced, focus stays. |
| 10 Zoom, high contrast | **Problem (medium), fixed:** `Ctrl` + `=` did nothing, because Tauri turns WebView2's zoom keys off by default (WCAG 1.4.4). The main window now has `zoomHotkeysEnabled`; checked on macOS: `⌘` + `=` five times gives about 200 % with nothing cut off. High contrast (Windows "Night sky"): pass, borders, text, checkbox and step indicator stay visible. |

**Problem (medium), fixed:** NVDA read every letter with the voice of the app language, also German or French letters in an English app. The letter text now carries `lang` with the letter's language (`get_case` returns it for the case and its children), so screen readers switch voice.

Low, left open: toasts include their close button in the announcement ("Dismiss message"); the "Mark as sent …" button is read as "Mark as sent ."; `aria-keyshortcuts` is read as "Meta+2 Control+2". None of them is severity "high".

## Screen reader test protocol (B6)

Run it once with **VoiceOver** (macOS, Safari WebKit via the app) and once with **NVDA** (Windows, WebView2), using a test database (never real data).

For each step, write down: passed / problem (what was announced, what was expected).

1. **Start:** the window title and the dashboard heading are announced.
2. **Skip link:** `Tab` once → "Skip to content"; `Enter` → focus in the main area.
3. **Navigation:**
   - Go through all six entries. The current one is announced as current page.
   - `⌘`/`Ctrl` + `2` switches to Cases, and the heading "Cases" is announced.
4. **Onboarding** (fresh database):
   - All form fields have labels.
   - Errors are announced.
   - The step indicator announces the current step.
5. **Catalog → create requests:**
   - Use the filters.
   - Choose a profile.
   - Create requests and hear the result message.
6. **Case:**
   - The letter text is readable.
   - The unreviewed-template notice is announced before the letter.
   - Open the status dialog. Focus stays in the dialog, `Esc` closes it, and focus returns.
7. **Dashboard:**
   - The progress figure is announced with its numbers.
   - The chart table is readable via "Show as table".
   - The broker table is readable by rows and columns, with the state as text.
   - Filter and search can be used.
8. **Settings:**
   - Change the language. The new language is announced, and the `lang` attribute changes.
   - Set the re-check interval.
9. **Toasts:** success and error messages are announced without moving focus.
10. **Zoom 200 %** and **high contrast** (Windows): nothing is cut off, and swatches stay visible.

Results go into `PO-STATUS.md` (daily log) and problems into GitHub issues with the label `accessibility`. B6 is ticked off when both runs have passed with no open problem of severity "high".
