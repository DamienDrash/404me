# User guide

This guide explains how to use 404ME, step by step. It covers the desktop app and the command line `404me`. Both use the same encrypted database on your device.

> 404ME is a tool, not legal advice. You send the requests yourself and in your own name, or with a written mandate for someone else. If a broker rejects a request and you are unsure, a consumer protection organisation or a lawyer can help. Background: [legal/LEGAL-FRAMEWORK.md](legal/LEGAL-FRAMEWORK.md).

**Contents**

- [1. Set up](#1-set-up)
- [2. Create requests](#2-create-requests)
- [3. Send](#3-send)
- [4. Replies](#4-replies)
- [5. Deadlines, reminders, complaints](#5-deadlines-reminders-complaints)
- [Dashboard](#dashboard)
- [6. Found again](#6-found-again)
- [7. Evidence and dossier](#7-evidence-and-dossier)
- [Several people, mandates](#several-people-mandates)
- [Languages](#languages)
- [Your data on this device](#your-data-on-this-device)
- [Keyboard and screen readers](#keyboard-and-screen-readers)
- [Troubleshooting](#troubleshooting)

## 1. Set up

**Installing.** Download the installer for your system from the release page and check it against `SHA256SUMS` if you like (see [RELEASING.md](RELEASING.md#verifying-a-release)).

- **macOS:** open `404ME_<version>_macOS-signed.dmg` and drag 404ME to Applications. It is signed and notarized by Apple and opens without a warning.
- **Windows:** the installer is not code-signed. On first start Windows may show "Windows protected your PC": choose **More info** → **Run anyway**. The installer needs no administrator rights; WebView2 is part of Windows 11.
- **Linux:** use the AppImage (make it executable) or install the `.deb`.

**App:** on first start, 404ME walks you through three steps.

1. **Set up.** This creates the encrypted database. Your operating system may ask for access to the keychain; the database key is stored there.
2. **Profile.** Enter whose data should be deleted: name, address and email addresses, and optionally earlier addresses, phone numbers and birth date. Only enter what a broker needs to find you. You can add more profiles later.
3. **Sending.** Either enter your mail account (SMTP, optionally IMAP for replies) or choose to send drafts yourself.

For the mail account, use an **app password** if your provider offers one. The password is stored in the keychain, never in a file.

**Command line:**

```bash
404me init            # create the encrypted database
404me profile add     # your details
404me mail setup      # optional: SMTP/IMAP account
404me mail test       # optional: check the account
```

## 2. Create requests

The **broker catalog** lists every broker with its category, country, contact channel and the date it was last verified. In the app, open *Broker catalog*, filter by category or country, choose the profile, and click *Create requests*.

There are three types of request:

- **Objection + erasure** (default): objection to advertising use (Art. 21 GDPR), erasure (Art. 17), entry in the suppression list, and notification of recipients (Art. 19).
- **… plus access (Art. 15):** also asks which data the broker holds, where it came from, and who received it.
- **Access only.**

For the first two you can add **your own reasons** (app: *Add your own reasons*; CLI: `--objection-reasons "…"`). Only with reasons relating to your particular situation does the letter also object under Art. 21(1) GDPR and ask the broker to restrict use while it checks them; without reasons it objects to advertising under Art. 21(2), which needs none.

Credit agencies receive an adapted letter, because their scoring is subject to separate rules.

```bash
404me brokers --category address-broker
404me request --category address-broker      # or: 404me request --broker <id>
404me show <reference>                       # read the letter before sending
```

Every case has a reference such as `404ME-7KQ2MX`. It goes into the subject line, so replies can be matched.

**Unreviewed templates:** the German letter template has been written with care. The translations have **not yet been checked by a lawyer**. If your letter is in such a language, the app shows a notice above the letter, and the command line prints one. Read the letter before you send it.

## 3. Send

A letter goes out through one of four channels. The catalog suggests the right one for each broker.

| Channel | How |
|---|---|
| **Email through your account** | App: *Send* in the case, or *Send all drafts* in *Cases*. CLI: `404me send <ref>` or `404me send --all-drafts`. A limit per hour (default 20) protects your account from being blocked by your provider. |
| **Email from your own mail program** | App: *Save as .eml*. CLI: `404me draft <ref>`. Then send the file yourself and confirm: `404me mark-sent <ref> --channel draft`. |
| **Web form** | The *form assistant* opens the broker's form in a separate window and shows the text to copy. You fill in the form yourself; 404ME does not fill forms automatically or solve CAPTCHAs. Take a screenshot and attach it as evidence. |
| **Letter** | Print the letter, send it by post (registered mail if you like), and confirm the date. |

The one-month deadline (Art. 12(3) GDPR) starts on the day you send. Until then, the deadline in the letter is updated every day. After sending, the letter is fixed.

## 4. Replies

With IMAP set up, *Settings → Fetch replies now* (CLI: `404me reply sync`) reads new mails. Nothing on the server is changed. Replies are matched to cases by their reference or mail headers, and stored as evidence.

404ME suggests what a reply means. **You decide** and set the status:

| Suggestion | Meaning | Typical next status |
|---|---|---|
| Confirmed | Data deleted, blocked or put on the suppression list | Completed (outcome: deleted) |
| No data | The broker says it holds no data about you | Completed (outcome: no data) |
| Identity query | The broker asks for proof of identity | Query → *Answer identity query* (never send an ID copy unprompted) |
| Extension | The broker extends the deadline | *Record extension* (at most 3 months in total) |
| Rejected | The broker refuses | Rejected → complaint or advice |
| Auto-reply | Out of office or ticket confirmation | No change |

Replies that came by post or another channel can be added by hand (`404me reply add <ref> <file.eml>`).

If a completed case was recorded with the wrong outcome, correct it. In the app, use the switch in the case. On the command line: `404me outcome <ref> deleted` or `404me outcome <ref> no-data`.

## 5. Deadlines, reminders, complaints

The app checks deadlines on start and then every hour; on the command line run `404me tick` (for example daily via cron).

1. **Deadline passed:** the case becomes *Overdue* and a **reminder** is drafted with a new short deadline.
2. **Still no answer:** a **complaint** to the data protection authority responsible for you (Art. 77 GDPR) is drafted, with the timeline attached. You file it yourself (online form, mail or post) and confirm with *Complaint filed* (`404me complaint-filed <ref>`).
3. **Rejected or unclear:** *Hand over for advice* (`404me escalate <ref>`) marks the case and exports a dossier for a consumer protection organisation or a lawyer.

The badge on *Dashboard* and *Cases* shows how many things need your attention.

## Dashboard

The dashboard is the start screen. It answers three questions: *Where am I listed? How far along am I? What happened when?*

**It only shows what is evidenced.** A sent request does not prove that a broker has your data, and silence does not prove a deletion. Every broker therefore has a **listing state** that comes from stored evidence only:

| State | Based on |
|---|---|
| Unknown | No evidence yet (request drafted or sent, no reply) |
| Listed | A search finding, or a broker reply showing data is held |
| Removal in progress | Listed, and a request is open |
| Removed | The broker confirmed deletion |
| Not listed | The broker states it holds no data |
| Listed again | Found again after a completed case |
| Stuck | Rejected, overdue, reminded, complaint or escalated |

Next to each state, the dashboard shows its source ("according to the broker's reply of …", "your finding of …").

- **Progress** = (removed + not listed) ÷ brokers you actually sent a request to. It is always shown together with the numbers.
- **Progress over time** is a chart of the states per week. A table version is in *Show as table*. Hover over the chart (or focus it with the keyboard) to see the numbers of a week.
- **Where you are listed:** a table of brokers with filter and search. A click opens the case.
- **Search again:** after a deletion, 404ME reminds you after the re-check interval (default **6 months**, adjustable in *Settings*, 1–24 months; CLI `404me recheck 6`) to check whether the entry is back.
- **History:** what happened when, newest first.

Command line:

```bash
404me dashboard                   # progress, states, table, re-checks due
404me dashboard --json            # for scripts
404me history --broker <id>       # history of one broker
```

## 6. Found again

If your entry appears again after a completed case, record it: *Found again* in the case, or `404me found <broker> --url <url>`. The broker moves to *Listed again*, and a new request becomes possible. For people-search sites that are cleared for it, `404me search` checks for your entry (at most one search per broker and minute, no automatic crawling).

## 7. Evidence and dossier

Every sent and received mail, every attachment (screenshots, letters) and every status change is kept with a timestamp. *Export dossier* (CLI: `404me dossier <ref>`) writes a ZIP with:

- the timeline,
- the letters,
- the mails,
- the attachments,
- the broker's current listing state.

Use it for a complaint or for advice.

## 8. Data leaks

*Data leaks* (CLI: `404me leaks`) shows which known leaks concern you, what leaked, and what to do. Details and the legal background: [LEAKS.md](LEAKS.md).

1. **Get the list.** *Update list* (`404me leaks update`) downloads the public list of known leaks from Have I Been Pwned. No personal data is sent.
2. **Find your leaks.** Most private first:
   - name the services you have accounts with (`404me leaks check --domain adobe.com --domain …`) – matched on your device;
   - scan the senders in your mailbox (`404me leaks check --mailbox`) – reads only who wrote to you, keeps only matches;
   - search your email addresses at Have I Been Pwned (`404me leaks hibp-key`, then `404me leaks check --hibp`) – needs your own paid key and your consent, because the addresses are sent to HIBP. Only this shows that your address itself was in a leak.
3. **Protect yourself.** Each leak lists steps that fit what leaked: change passwords, turn on two-factor sign-in, check statements, watch for phishing or identity theft. Tick them off as you go.
4. **Ask the company.** Enter whom to write to (from the company's privacy notice), then draft the access request (`404me leaks request <leak>`, optionally `--erase`). It runs as a case with the usual deadline and reminder.
5. **If your data were affected** (HIBP found your address, or the company confirmed it – record that with *Confirm*): you can draft a compensation claim (`404me leaks damages <leak>`, optional amount and your own description of the consequences) and a complaint to your authority (`404me complain <ref> --reason breach`). Both are your decision; 404ME never sends or claims anything on its own, and it does not draft claims for someone else.

## Several people, mandates

Under *Profiles* you can add more people, for example relatives. If you act for someone else, they must give you a **written mandate**. *Print mandate* (CLI: `404me mandate <broker> --valid-until <date>`) creates one for them to sign. If you help other people regularly or as an organisation, read [ORGANISATIONS.md](ORGANISATIONS.md) first.

## Languages

The app and the command line are available in English, German, French, Spanish, Italian, Russian, Bulgarian and Turkish. Choose the language in *Settings*, or use `--lang` or `FOUR04ME_LANG` on the command line.

Letters are written in the language of the broker's country by default; you can choose another letter language per profile. A complaint and a mandate are written in the language of your own country, because they go to your authority or are signed by you.

## Your data on this device

- Everything is stored in an encrypted database (SQLCipher). The key is kept in your operating system's keychain.
- The data folder is shown in *Settings → Data on this device*.
- To delete one person, delete the profile; all of that person's cases are deleted with it.
- To delete everything:
  1. Quit the app.
  2. Delete the data folder.
  3. Remove the entries of the service "404ME" from the keychain.
- 404ME contacts only:
  - your mail server,
  - GitHub, if you choose to update the catalog (the update is signed),
  - search pages of cleared brokers, when you start a search,
  - Have I Been Pwned, when you update the leak list (no personal data) or search your addresses there (your addresses, with your own key and consent).

  There is no telemetry.

## Keyboard and screen readers

- **Shortcuts:** the main screens can be reached with `Ctrl`/`⌘` + `1` to `6`: Dashboard, Cases, Catalog, Profiles, Settings, Help. `⌘B` collapses or expands the sidebar, `⌘K` jumps to the case search.
- **Labels:** all controls have text labels, and states never rely on colour alone.
- **Charts:** every chart has a table version.

If something cannot be used with the keyboard or a screen reader, please [report it](https://github.com/DamienDrash/404me/issues/new/choose).

## Troubleshooting

| Problem | What to do |
|---|---|
| "hourly limit reached" | Wait; the limit protects your mail account. Change it in the mail settings. |
| Login fails (SMTP/IMAP) | Use an app password; check host, port and TLS mode; `404me mail test`. |
| Keychain access denied at start | Allow 404ME access in the system dialog; without the key the database cannot be opened. |
| A broker's address bounces | Report it via [a broker issue](https://github.com/DamienDrash/404me/issues/new?template=broker.yml); use the web form or letter meanwhile. |
| Reply not matched | Check that the subject still contains the reference; add it with `404me reply add`. |

More help: `404me --help`, `404me <command> --help`, the *Legal & help* screen in the app, and [GitHub Issues](https://github.com/DamienDrash/404me/issues).
