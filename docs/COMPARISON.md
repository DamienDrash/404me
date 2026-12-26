# 404ME compared with data removal services

Unless a section says otherwise, all facts about other services were read on **3 December 2026** from the sources linked below each table, mostly the vendors' own pricing pages and help centres. Prices are shown in the currency the page used, for one person, without tax; promotions, regional prices and taxes differ. Where a vendor's page refused automated access, the fact comes from a search snippet or a review and is marked *(not verified at source)*. *unknown* means the sources did not say. If something here is out of date or wrong, please [open an issue](https://github.com/DamienDrash/404me/issues) with a source.

404ME's own column describes version 1.0.0-rc.1.

## What it costs

| | Cheapest plan, 1 person | 5 years on that plan | Covers Germany / EU |
|---|---|---|---|
| **404ME** | **free** | **€0** | **yes** (GDPR, 184 brokers, mostly European address traders, credit agencies, directories and ad tech) |
| Incogni | Standard €11.98/month or €71.88/year (shown as 50 % off €143.76); Unlimited €143.88/year | €359 at the discounted yearly price, €719 at the undiscounted one | yes, all EU countries *(help centre, not verified at source)* |
| DeleteMe | Standard $129/year; Premium $180/year | $645 | selected countries incl. Germany, France, Italy, Spain, Netherlands; no euro price |
| Datenputzer | Basis-Schutz €5/month; Tiefenreinigung €7/month (yearly billing −35 %/−30 %, total not shown) | about €195–300 | yes, German-speaking market |
| Optery | Core $3.99/month or $39/year; Extended $149/year; Ultimate $249/year | $195 (Core) | no (US, CA, AU, NZ, ZA) |
| Kanary | Core $250/year; Advanced $500/year | $1,250 | no (US, UK, others case by case) |
| Onerep | $14.95/month or $99.96/year *(reviews, not verified at source)* | about $500 | no (US) |
| Privacy Bee | Essentials about $96/year (billed yearly) | about $480 | not stated (US company) |
| Aura | only in a bundle with identity theft protection, $144/year | $720 | not stated |
| Norton Privacy Monitor Assistant | $109.99/year or $12.99/month | $550 | no (US, CA, UK) |
| datenanfragen.de | **free** (non-profit) | **€0** | yes (GDPR) |

Mozilla Monitor Plus, a paid removal service, shut down on 17 December 2025; the free breach alerts continue. Bitdefender Digital Identity Protection (€34.99 for the first year in Germany) monitors and alerts but does not say it sends removal requests to brokers.

## How they work

| | 404ME | Incogni | DeleteMe | Datenputzer | Optery | datenanfragen.de |
|---|---|---|---|---|---|---|
| **Who sends the requests** | you, from your own mailbox (or as a letter) | Incogni, in your name | DeleteMe, for you | Datenputzer, "on your behalf" | Optery, as your authorised agent | you |
| **Your personal data goes to** | nobody – stays on your device, encrypted | Incogni | DeleteMe | Datenputzer | Optery | nobody (the site says it never sees your data) |
| **Power of attorney** | none needed | signed authorisation form | unknown | none (it says it does not represent you) | limited power of attorney, optional but "highly recommended" | none needed |
| **Account** | none | yes | yes | yes | yes | none |
| **Open source** | **yes, MIT or Apache-2.0** | not stated | not stated | not stated | not stated | yes, MIT (database CC0) |
| **Brokers / sites** | 184 verified brokers, 28 data protection authorities | 420+ | not stated | over 100 *(PC-Welt)* | 375+ (Core) to 620+ (Ultimate) | company database, count not stated |
| **Deadlines, reminders, complaint to the authority** | yes, tracked; complaint (Art. 77) pre-filled | repeat requests | continuous rescans | unknown | continuous rescans | no tracking |
| **Keeps working when you stop paying** | yes, nothing to pay | unknown | no (subscription) | no (subscription) | free tier: self-service only | yes |

## Other free, open-source tools

These send requests from your own mailbox, like 404ME. Read on **26 December 2026** from each project's own repository; "not stated" means its README and linked documentation did not say.

| | 404ME | Delistd | Eraser |
|---|---|---|---|
| **Companies** | 184, each checked on the company's own website | about 1,100 by email, 1,400+ listed | 750+ |
| **Approach** | you choose the brokers | emails every broker in the scope you choose, repeats on a schedule | emails every broker, scheduled if you set it up |
| **Interface** | desktop app, command line | web interface on your computer, command line | web interface on your computer, command line |
| **Languages** | 8 (interface and letters) | interface 35; letters in the broker's language where a translation exists | not stated |
| **Laws** | GDPR | GDPR, UK GDPR, CCPA and others | GDPR, CCPA |
| **Replies** | read via IMAP, you confirm the status | read via IMAP and classified | tracked |
| **Complaint to the authority** | pre-filled letter, evidence as ZIP | complaint letters in 24 languages, evidence report | not stated |
| **Local data** | whole database encrypted, key in the OS keychain | mail passwords encrypted; for the rest, encryption is not stated | not stated |
| **macOS download** | signed and notarised | unsigned | build from source |
| **Sign in with Microsoft** | no, app password | yes | not stated |
| **Fills in web forms** | no, shows the text to copy | yes, with Chrome | no, listed as pending tasks |
| **Data leaks** | yes | not stated | not stated |
| **Licence** | MIT or Apache-2.0 | MIT | MIT |
| **Last change** | December 2026 | December 2026 | January 2026 |

Delistd reaches far more companies, and that is the main reason to choose it. The other side: every company you write to receives your details, including those that held nothing about you. 404ME therefore keeps a smaller list, each entry checked at its source.

## What paid services have and 404ME does not

To be fair about the gaps:

| Feature | Who has it |
|---|---|
| Far more brokers and people-search sites | Incogni (420+), Optery (up to 620+), Privacy Bee (up to 1,386). 404ME has 184, each with source and date; [add a broker](../CONTRIBUTING.md) |
| Someone else sends and follows up for you | Incogni, DeleteMe, Datenputzer, Optery, Kanary. With 404ME you send from your own mailbox – which is also why your data never leaves your device and no power of attorney is needed |
| Web forms filled in for you, CAPTCHAs handled | the paid services do this with staff or automation. 404ME's form assistant opens the form in a separate window and shows the text to copy; you fill it in, and 404ME never solves CAPTCHAs ([why](../README.md#what-404me-deliberately-does-not-do)) |
| Scans of people-search sites for your name | Optery, Kanary, Privacy Bee, DeleteMe. 404ME searches only approved sites and only when you start it |
| Phone and chat support | the paid services. 404ME has [issues](https://github.com/DamienDrash/404me/issues) and the [user guide](USER-GUIDE.md) |

## Sources

- **Incogni:** [pricing](https://incogni.com/pricing) · [countries](https://support.incogni.com/hc/en-us/articles/5285682832402) *(not verified at source)* · [authorisation form](https://support.incogni.com/hc/en-us/articles/4906020548754-Why-do-I-have-to-sign-the-Authorization-form) *(not verified at source)*
- **DeleteMe:** [pricing](https://joindeleteme.com/pricing/) · [premium pricing](https://joindeleteme.com/pricing/?premium=true) · [international](https://joindeleteme.com/international/)
- **Datenputzer:** [home and pricing](https://www.datenputzer.de/) · [PC-Welt, broker count](https://www.pcwelt.de/article/2201391/persoenliche-daten-im-internet-loeschen.html)
- **Optery:** [pricing](https://www.optery.com/pricing/) · [new countries](https://www.optery.com/optery-launches-in-australia-new-zealand-and-south-africa/) · [limited power of attorney](https://help.optery.com/en/article/how-does-the-optery-limited-power-of-attorney-lpoa-for-authorized-agent-work-1cl3pzk/)
- **Kanary:** [pricing](https://www.kanary.com/pricing) · [home](https://www.kanary.com/)
- **Onerep:** [pricing](https://onerep.com/pricing) (refused automated access) · [Costbench](https://www.costbench.com/software/data-removal/onerep/) · [Krebs on Security on Mozilla and Onerep](https://krebsonsecurity.com/2025/11/mozilla-says-its-finally-done-with-two-faced-onerep)
- **Privacy Bee:** [pricing](https://www.privacybee.com/pricing)
- **Aura:** [pricing](https://www.aura.com/pricing)
- **Norton:** [Privacy Monitor Assistant](https://us.norton.com/products/privacy-monitor-assistant) *(price from a search snippet)*
- **Mozilla Monitor Plus:** [shutting down](https://support.mozilla.org/en-US/kb/monitor-plus-shutting-down)
- **Bitdefender:** [Digital Identity Protection (DE)](https://www.bitdefender.com/de-de/consumer/digital-identity-protection)
- **datenanfragen.de:** [home](https://www.datenanfragen.de/) · [open source](https://www.datenanfragen.de/open-source/)
- **Delistd:** [repository](https://github.com/drumandbytes/delistd) · [security model](https://github.com/drumandbytes/delistd/blob/main/docs/security.md)
- **Eraser:** [repository](https://github.com/digisamroc/eraser)

Also free: the [Verbraucherzentrale model letters](https://www.verbraucherzentrale.de/node/35853) for access and erasure, which 404ME's letters draw on ([sources](legal/TEMPLATE-SOURCES.md)).
