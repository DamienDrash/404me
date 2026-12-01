# Letter templates – sources for every clause

> **Not legal advice. Not reviewed by a lawyer.** The letter templates in `templates/<lang>/*.j2` are derived from documented, published model letters (data protection authorities, consumer advice centres, datenanfragen.de) and from official guidance (the GDPR text and EDPB guidelines). Nobody with legal qualifications has checked them in writing; `templates/reviews.json` is therefore empty. Agreement with a model letter does not mean a clause is effective, and a clause that no model letter contains is not necessarily wrong. Read each letter before you send it and adapt it to your case.
>
> **Lawyers in the community are invited to improve the templates** – see [issue #7](https://github.com/DamienDrash/404me/issues/7). Please cite a source for every change, in the same form as below.

German (`templates/de/`) is the reference version. The other seven languages (en, fr, es, it, ru, bg, tr) carry the same clauses; for French, Spanish, Italian and Bulgarian the wording follows the terms of the official GDPR text in that language (e.g. *droit d'opposition / prospection*, *derecho de oposición / mercadotecnia directa*, *diritto di opposizione / marketing diretto*, *право на възражение / директен маркетинг*). There is no official Russian or Turkish GDPR text; those versions use common legal terms and need a native-speaker legal review. The English version cites the EU GDPR, not the UK GDPR.

## 1. Sources

All sources were retrieved on **30 November 2026**; the sources for the data-leak letters (EDPB-BN to CJEU/BGH) on **1 December 2026**. The archive in [`sources/`](sources/README.md) holds, for every source, the SHA-256 of the bytes retrieved and a Wayback Machine snapshot; the 12 documents whose licence allows it (datenanfragen.de CC0, EDPB, CNIL CC BY-ND, ICO OGL v3) are stored there unmodified.

| Key | Publisher | Document | URL | Date per document |
|---|---|---|---|---|
| GDPR | European Union | Regulation (EU) 2016/679, all language versions | https://eur-lex.europa.eu/eli/reg/2016/679/oj | 27.04.2016 |
| EDPB-ACC | European Data Protection Board | Guidelines 01/2022 on data subject rights – Right of access, v2.0 | https://www.edpb.europa.eu/system/files/2023-04/edpb_guidelines_202201_data_subject_rights_access_v2_en.pdf | 28.03.2023 |
| EDPB-CF | European Data Protection Board | Template complaint form (DE) | https://edpb.europa.eu/system/files/2024-05/edpb_20230620_templatecomplaintform_de.pdf | 20.06.2023 |
| LfDI-BW-A | Landesbeauftragter für Datenschutz und Informationsfreiheit Baden-Württemberg | Model letter: access under Art. 15 | https://www.baden-wuerttemberg.datenschutz.de/wp-content/uploads/2020/07/Muster-Auskunftsanspruch-nach-Art.-15-DS-GVO_20200708.pdf | 08.07.2020 |
| LfDI-BW-W | LfDI Baden-Württemberg | Model letter: objection to advertising, Art. 21(2) | https://www.baden-wuerttemberg.datenschutz.de/wp-content/uploads/2020/01/Muster-LfDI-BW-Werbewiderspruch-Stand-13.01.2019.docx | 13.01.2019 |
| BayLDA-A | Bayerisches Landesamt für Datenschutzaufsicht | Model: access request, Art. 15 | https://www.lda.bayern.de/media/muster/Muster_Auskunftsersuchen_012024.docx | 20.08.2024 |
| BayLDA-L | BayLDA | Model: erasure request, Art. 17 | https://www.lda.bayern.de/media/muster/Loeschung.docx | 25.05.2019 |
| BayLDA-W | BayLDA | Model: objection to processing based on legitimate interests | https://www.lda.bayern.de/media/muster/Widerspruch%20Verarbeitung%20Interessenabwaegung.docx | 25.05.2019 |
| LDA-BB-A | Landesbeauftragte für den Datenschutz Brandenburg | Model letter: access | https://www.lda.brandenburg.de/sixcms/media.php/9/Musterschreiben_Auskunft.pdf | 16.11.2025 |
| LDA-BB-W | LDA Brandenburg | Model letter: objection | https://www.lda.brandenburg.de/sixcms/media.php/9/Musterschreiben_Widerspruch.pdf | 16.11.2025 |
| DSB-AT | Österreichische Datenschutzbehörde | Access request form, Art. 15 | https://dsb.gv.at/sites/site0344/media/downloads/antrag_an_den_verantwortlichen_recht_auf_auskunft_art_15.pdf | April 2020 |
| VZ-DM | Verbraucherzentrale | Model letter: objection to direct marketing and blocking | https://www.verbraucherzentrale.de/media/32497/download?file=widerspruch_gegen_direktmarketing_und_sperrung_von_daten_ggue_werbetreibenden1.pdf | November 2025 |
| VZ-WL | Verbraucherzentrale | Model letter: objection under Art. 21(1) and erasure under Art. 17(1)(c) | https://www.verbraucherzentrale.de/media/32495/download?file=widerspruch_gegen_datenverarbeitung_und_loeschung.pdf | October 2025 |
| VZ-L | Verbraucherzentrale | Model letter: erasure under Art. 17 | https://www.verbraucherzentrale.de/media/32498/download?file=personenbezogene-daten-dsgvo-loschung-nach-art.17.pdf | October 2025 |
| VZ-overview | Verbraucherzentrale | Overview of data protection model letters (notes on ID copies and blocking) | https://www.verbraucherzentrale.de/musterbriefe/digitale-welt/datenschutz-35853 | 06.05.2026 |
| VZ-NDS | Verbraucherzentrale Niedersachsen | Notes on the direct marketing objection ("block rather than delete") | https://www.verbraucherzentrale-niedersachsen.de/musterbriefe-und-tools/digitale-welt/datenschutz/widerspruch-gegen-datenverarbeitung-fuer-direktmarketing-und-sperrung-personenbezogener-daten-gegenueber-werbetreibenden-122760 | 04.06.2026 |
| VZHH | Verbraucherzentrale Hamburg | Model letter: objection to advertising | https://www.vzhh.de/themen/musterbriefe/musterbrief-werbung-widersprechen-werbewiderspruch | 23.11.2026 |
| DA | Datenanfragen.de e. V. (CC0) | Templates `access-default`, `erasure-default`, `objection-default`, `admonition`, `complaint` | https://github.com/datenanfragen/data/tree/master/templates/de | last commit 17.01.2026 |
| CNIL-M | CNIL | Model mandate for exercising rights (recommendation 2021-070) | https://cnil.fr/sites/cnil/files/atoms/files/mandat-type_-_exercice_des_droits.pdf | 2021 |
| ICO-E / ICO-O | Information Commissioner's Office (UK) | Templates "Right to erasure" and "Right to object" | https://ico.org.uk/media2/migrated/4026586/raising-a-concern-erasure.docx · https://ico.org.uk/media2/migrated/4026587/raising-a-concern-right-to-object.docx | undated |
| EDPB-BN | European Data Protection Board | Guidelines 9/2022 on personal data breach notification under GDPR, v2.0 | https://www.edpb.europa.eu/system/files/documents/2023-04/edpb_guidelines_202209_personal_data_breach_notification_v2.0_en.pdf | 28.03.2023 |
| EDPB-BX | European Data Protection Board | Guidelines 01/2021 on examples regarding personal data breach notification | https://edpb.europa.eu/system/files/documents/2022-01/edpb_guidelines_012021_pdbnotification_adopted_en.pdf | 14.12.2021 |
| EDPB-BG | European Data Protection Board | Guidelines at a glance – personal data breaches | https://www.edpb.europa.eu/system/files/2026-10/edpb_guidelines-at-a-glance_data_breaches_en.pdf | March 2025 |
| DA-DL | Datenanfragen.de e. V. (CC0) | Template: access request after a data breach (DRK Brandenburg case) | https://raw.githubusercontent.com/datenanfragen/data/19bf3b550709a05e4199e3ab8b6cac59449dd7e8/templates/de/access-drk-brandenburg-datenleck.txt | commit 19bf3b5 |
| ICO-DB / ICO-RT | Information Commissioner's Office (UK) | Pages "What steps can I take if I've been affected by a personal data breach?" and "Can I take legal action against the organisation?" | https://ico.org.uk/for-the-public/ | undated |
| VZ-DL / VZ-NDS-DL | Verbraucherzentrale / Verbraucherzentrale Niedersachsen | Advice pages on data leaks (claims, how to react) | https://www.verbraucherzentrale.de/wissen/digitale-welt/datenschutz/datenlecks-pruefen-sie-schnell-und-kostenlos-ihre-ansprueche-89850 | 2026 |
| TW-FB | Stiftung Warentest (test.de) | Article on compensation after the Facebook scraping leak | https://www.test.de/datenleck-schmerzensgeld/ | 15.07.2026 |
| CJEU / BGH | Court of Justice of the EU; Bundesgerichtshof | Judgments C-300/21 (04.05.2023), C-340/21 (14.12.2023), C-456/22 (14.12.2023), C-687/21 (25.01.2024), C-741/21 (11.04.2024), C-590/22 (20.06.2024), C-200/23 (04.10.2024), C-526/24 (19.03.2026); BGH VI ZR 10/24 (18.11.2024) | official texts, see sources index | |
| ITRK | IT-Recht Kanzlei (article, controller's view) | Advertising objection in online retail | https://www.it-recht-kanzlei.de/werbewiderspruch-dsgvo-online-handel-voraussetzungen-muster.html | 25.03.2025 |

## 2. Clause map

Template names: `bundle` (objection + erasure, the normal case), `bundle/credit` (branch for credit agencies), `access`, `reminder`, `identity_reply`, `complaint`, `mandate`. Variables that switch a clause on are given in brackets.

### 2.1 `bundle` – objection and erasure

| Clause | Legal basis | Derived from |
|---|---|---|
| Objection to processing for direct marketing incl. address trading | GDPR Art. 21(2) | LfDI-BW-W, VZ-DM, VZHH, DA `objection-default` |
| … including profiling related to direct marketing | GDPR Art. 21(2) (wording of the Article) | LfDI-BW-W, VZ-DM, DA |
| Objection also covers fundraising, market and opinion research *insofar as they serve direct marketing* | GDPR Art. 21(2) | LfDI-BW-W names these purposes. Whether market research falls under Art. 21(2) is disputed, so the template only claims them where they serve direct marketing (conservative choice) |
| Data may no longer be processed for these purposes | GDPR Art. 21(3) | VZ-DM, VZHH ("Art. 21 Abs. 2 und 3") |
| Objection under Art. 21(1) with the person's own grounds and restriction while it is assessed [`objection_reasons`] | GDPR Art. 21(1), Art. 18(1)(d) | BayLDA-W, VZ-WL, LDA-BB-W (grounds required), DA (`{objection_reason}`), LDA-BB-W and DA (restriction). Without own grounds the clause is left out: Art. 21(1) requires grounds "relating to his or her particular situation", and Art. 21(2) needs none (conservative choice; LDA-BB-W) |
| Precautionary withdrawal of any consent, with effect for the future | GDPR Art. 7(3) | LfDI-BW-W ("hilfsweise"), DA, VZ-L ("vorsorglich") |
| Erasure without undue delay of all data, in particular Art. 17(1)(c); point (b) where consent was relied on | GDPR Art. 17(1)(b), (c) | VZ-WL (lit. c), BayLDA-L, LDA-BB-W, DA (`erase_all`). The former blanket claim of point (d) (unlawful processing) was removed: VZ-L and BayLDA-L ask for a reason to be chosen and stated |
| Inform recipients of the erasure and name them to me | GDPR Art. 19 first and second sentence | VZ-DM, VZ-WL, VZ-L, DA, LDA-BB-W |
| Data made public: inform other controllers (e.g. search engines) of the request to erase links, copies, replications [`broker.publishes`, set for people-search sites and directories] | GDPR Art. 17(2) | DA `erasure-default`, BayLDA-L |
| On refusal: state the specific reasons and legal basis | GDPR Art. 12(4), Art. 17(3) | VZ-WL, VZ-L, BayLDA-L, DA |
| Even on refusal, no further processing for direct marketing, including disclosure for it; block accordingly | GDPR Art. 21(3) | VZ-WL, VZ-L ("umgehend zu sperren"), VZ-DM and VZ-NDS ("block rather than delete"). Worded as a consequence of Art. 21(3) instead of a general blocking demand (conservative choice) |
| No objection to a minimal, preferably hashed suppression list used only to honour the objection | GDPR Art. 6(1)(f) (controller's basis) | VZ-DM, VZ-NDS (suppression), ITRK (suppression file on Art. 6(1)(f)). Deliberately **not** worded as consent, which would be revocable under Art. 7(3). Whether a suppression list after erasure is permissible is unsettled (see `LEGAL-FRAMEWORK.md`) |
| Optional access request incl. free copy and source [`with_access`] | GDPR Art. 15(1)(g), 15(3) | LfDI-BW-A, LDA-BB-A, DA |
| Request covers all brands and services of the controller | – | DA `access-default` |
| Identification data; birthdate only if the broker matches on it [`broker.matching_fields`] | GDPR Art. 5(1)(c), Art. 12(6) | LfDI-BW-W (name, address, phone, email); EDPB-ACC section 3.3 (data minimisation) |
| Additional information only on reasonable doubts; an ID copy generally not appropriate | GDPR Art. 12(6) | EDPB-ACC section 3.3. Not in any model letter, but backed by the primary source |
| Answer without undue delay, at the latest within one month of receipt, by date | GDPR Art. 12(3) | LfDI-BW-W, BayLDA-W, DA ("unverzüglich, spätestens innerhalb eines Monats nach Eingang"); EDPB-ACC section 5.3, example 32 (counting from receipt) |
| Acting on behalf with written mandate, original on request; reply to the representative | GDPR Art. 12 (general), EDPB-ACC section 3.4 | EDPB-ACC 3.4; CNIL-M. Whether § 174 BGB applies by analogy is open |

### 2.2 `bundle/credit` – credit agencies

| Clause | Legal basis | Derived from |
|---|---|---|
| Access incl. free copy, source, recipients, retention period | GDPR Art. 15(1), 15(3) | LfDI-BW-A, LDA-BB-A |
| Recipients of probability values (scores) in the last twelve months | GDPR Art. 15(1)(c) | LfDI-BW-A question 7 |
| Meaningful information about the logic involved where scores are computed | GDPR Art. 15(1)(h) | LfDI-BW-A questions 6–8, BayLDA-A, DA. CJEU C-634/21 and C-203/22 were not checked against the primary source |
| Objection to direct marketing incl. profiling | GDPR Art. 21(2) | as 2.1 |
| Art. 21(1) objection only with own grounds [`objection_reasons`]; restriction meanwhile | GDPR Art. 21(1), 18(1)(d) | BayLDA-W, VZ-WL. The former objection without grounds was removed |
| Erasure of data without (remaining) legal basis or past the retention period; notify recipients | GDPR Art. 17(1), Art. 19 | VZ-L (reason must fit); conditional wording kept |
| Precautionary withdrawal of consent | GDPR Art. 7(3) | as 2.1 |
| Reasons on refusal | GDPR Art. 12(4), 17(3) | as 2.1 |

### 2.3 `access`

| Clause | Legal basis | Derived from |
|---|---|---|
| Confirmation whether data are processed | GDPR Art. 15(1) | all access models |
| Free copy | GDPR Art. 15(3) | LfDI-BW-A, BayLDA-A, LDA-BB-A, DA |
| Purposes and categories of data | GDPR Art. 15(1)(a), (b) | LDA-BB-A, DA, DSB-AT |
| Recipients, by name where possible; safeguards for third countries | GDPR Art. 15(1)(c), 15(2) | EDPB-ACC section 4.3 (actual recipients); LDA-BB-A, DA, DSB-AT |
| Retention period or the criteria | GDPR Art. 15(1)(d) | DA, LDA-BB-A, DSB-AT |
| All available information on the source | GDPR Art. 15(1)(g) | all access models |
| Automated decision-making incl. profiling, logic involved | GDPR Art. 15(1)(h) | LfDI-BW-A, BayLDA-A, LDA-BB-A, DA |
| Legal basis asked for *voluntarily* | GDPR Art. 13(1)(c)/14(1)(c) (not part of Art. 15) | not in any model; kept as a voluntary question so it is not presented as an Art. 15 entitlement |
| All brands and services | – | DA |
| Deadline: without undue delay, at the latest one month after receipt | GDPR Art. 12(3) | LfDI-BW-A, BayLDA-A, DA; EDPB-ACC 5.3 |

### 2.4 `reminder`

| Clause | Legal basis | Derived from |
|---|---|---|
| Reference to date and reference number of the request; original quoted below | GDPR Art. 12(3) | DA `admonition` |
| Deadline expired; if an extension was recorded, the extended deadline is named [`parent.extended`] | GDPR Art. 12(3) second and third sentence | ICO-E/O ("tell me when…"); Art. 12(3). Without a recorded extension the letter says only that *no notice of an extension is on record* – it does not claim the controller never sent one (conservative choice) |
| 14 days to comply | – | DA ("zwei Wochen"), VZHH (14 days) |
| Announcement of a complaint | GDPR Art. 77 | DA, ICO-E/O |

### 2.5 `identity_reply`

| Clause | Legal basis | Derived from |
|---|---|---|
| Details already held by the controller; birthdate only if the broker matches on it | GDPR Art. 5(1)(c), Art. 12(6) | EDPB-ACC section 3.3 |
| Additional information only on reasonable doubts; ID copy generally inappropriate; please state specific doubts | GDPR Art. 12(6) | EDPB-ACC section 3.3 |
| Offer of a confirmation link or code by email | GDPR Art. 12(6) | EDPB-ACC section 3.3 (names these as less intrusive means) |
| If an ID is still deemed necessary: a redacted copy *can* be provided, to be deleted right after the check | GDPR Art. 5(1)(c), (e) | EDPB-ACC section 3.3 (redaction, note "ID card was checked"); VZ-overview (redact what is not needed). Worded as a possibility, not a commitment |
| "Matching should be possible; please process within the Art. 12(3) time limit" | GDPR Art. 12(3) | EDPB-ACC section 5.3, example 31: the time limit may be suspended while identity is verified. The former sentence "the time limit continues to run unchanged" was removed because it contradicted the guidelines |
| Representative branch [`mandate`] | – | EDPB-ACC section 3.4; CNIL-M art. 3 |

### 2.6 `complaint`

| Clause | Legal basis | Derived from |
|---|---|---|
| Complaint, complainant, controller with address | GDPR Art. 77(1) | EDPB-CF 3.2, 3.3.2 |
| Facts in chronological order | – | EDPB-CF 3.3.1 |
| No response: "despite a reminder" only if a reminder was actually sent [`parent.reminded`] | GDPR Art. 12(3) | DA `complaint`; factual accuracy |
| Obstruction (web form only / ID copy only): "in my understanding not compatible with" | GDPR Art. 12(2), (6) | EDPB-ACC executive summary and 3.3. Worded as the complainant's view rather than a finding (DA phrases it neutrally) |
| Requested remedy (full access / honour objection, erase, name recipients) [`parent.kind`, `broker.credit_agency`] | – | EDPB-CF 3.3.1 (state the infringement and the desired remedy) |
| Information on progress and outcome | GDPR Art. 77(2) | GDPR |
| Attachments: request and further correspondence; mandate in representative mode | – | EDPB-CF 3.3.2 e, 3.3.3 a, 3.3.3 h |
| Representative branch [`mandate`] | – | EDPB-CF 3.1, 3.2.2 |

### 2.7 `mandate`

| Clause | Legal basis | Derived from |
|---|---|---|
| Principal, representative, controller named | – | CNIL-M art. 1 |
| Rights ticked: objection, erasure + notification, restriction, withdrawal of consent, (access) | GDPR Art. 7(3), 15, 17, 18, 19, 21 | CNIL-M art. 1 (Art. 7, 15–18, 20–22) |
| Replies to the representative or directly to the principal | – | CNIL-M art. 5 |
| Data the representative may provide; no ID copy | GDPR Art. 5(1)(c) | CNIL-M art. 3 |
| Representative reports progress, in particular extensions; informs the controller on revocation | – | CNIL-M arts. 5, 6 |
| Purpose, validity, revocable | – | CNIL-M arts. 2, 6 |
| No damages claims, no disclosure to third parties | – | not in CNIL-M; project rule (CJEU C-526/24, RDG – see `LEGAL-FRAMEWORK.md`); 404ME also refuses `leak_damages` for represented profiles |
| Place, date, signature | – | CNIL-M; EDPB-CF 3.3.3 h |

### 2.8 `leak_access` – access request about a data leak

| Clause | Legal basis | Derived from |
|---|---|---|
| Public source of the leak (Have I Been Pwned, link), date, what leaked | – | Facts; HIBP data CC BY 4.0 |
| "My address is in the affected records" only when HIBP found it; else "I have or had an account" | – | Project rule: only true statements |
| Copy, purposes and categories, recipients (with safeguards for third countries), retention, source, automated decisions | GDPR Art. 15(1)(a)–(d), (g), (h), 15(2), 15(3) | as `access`; DA-DL (P19) |
| Incident questions: affected data (incl. password storage); kind and cause of the incident, times, unauthorised access; consequences and measures incl. advice on how to protect oneself; contact point; Art. 34 notification or the Art. 34(3) exception relied on. Introduced as *based on* Art. 34(2) and partly going beyond it | GDPR Art. 33(3)(b)–(d), 34(2), 34(3) | EDPB-BN paras. 85–87, 97–99; VZ-NDS-DL; ICO-DB; requested in addition, marked as such (P14–P17) |
| Request to be told about later findings (a request, not a claim) | – | DA-DL; ICO-DB (P18) |
| Optional erasure incl. account, withdrawal of consent, notify recipients, name retention duties; answer first, erase afterwards | GDPR Art. 7(3), 17(1)(a)(b), 17(3), 19 | as `bundle` |
| Never mentions compensation | – | Project rule (CJEU C-526/24) |
| One-month deadline, reference | GDPR Art. 12(3) | as `access` |

### 2.9 `leak_damages` – compensation claim after a data leak

| Clause | Legal basis | Derived from |
|---|---|---|
| Refers to the sent access request and the confirmed leak | – | Engine checks: request sent, leak confirmed, own profile |
| Right to compensation; security duty; burden of proof; exemption only if not in any way responsible for the event giving rise to the damage (wording of Art. 82(3), corrected in DE) | GDPR Art. 5(1)(f), 5(2), 24, 32, 82(1), 82(3); CJEU C-340/21 (operative part 3 and 5) | P20 |
| Loss of control as damage, also temporary; well-founded fear of misuse; no threshold of seriousness | BGH VI ZR 10/24; CJEU C-200/23 (operative part 5), C-340/21, C-300/21, C-456/22 | P21; C-526/24 deliberately not cited in this letter |
| The person's own description of the consequences (optional) | – | Strengthens the individual assessment |
| Sum named by the person, or a request for an offer; 14 days; bank details only on request | – | Project rule: no amount suggested by 404ME |
| Further steps: complaint, legal action | GDPR Art. 77, 79, 82(6) | |

### 2.10 `complaint`, reason `breach`

| Clause | Legal basis | Derived from |
|---|---|---|
| Leak named with date and what leaked; examine security, documentation of the breach, notification, answer to the access request | GDPR Art. 5(1)(f), 32, 33, 33(5), 34, 77 | EDPB template complaint form; EDPB-BN paras. 121–123; EDPB-BG (P24); only for confirmed leaks |
| Closing request after a leak access request: full access and, where Art. 34(1) applies, communication to the data subjects – what the authority can order | GDPR Art. 34(4), 58(2)(e) | EDPB-BN para. 99 (P23) |

## 3. Points that remain uncertain

These are the points where the model letters or the law leave real doubt. The templates take the more conservative option in each case.

1. Whether a typed or blanket Art. 21(1) objection is enough against address brokers and credit agencies – the templates only object under Art. 21(1) with the person's own grounds.
2. Whether a suppression list after erasure is permissible and how to word it – worded as "no objection", not as consent.
3. Whether market and opinion research fall under Art. 21(2) – included only insofar as they serve direct marketing.
4. Whether the time limit is suspended during identity checks (EDPB view, not case law) – the identity reply no longer claims either way.
5. Whether § 174 BGB applies by analogy to mandates and whether a scanned mandate by email suffices – unchanged, open.
6. Whether Russian- and Turkish-language letters are governed by the GDPR at all (Art. 3(2), Art. 27) or, towards Turkish controllers, by KVKK – not examined.
7. Whether an unauthorised third party counts as a "recipient" under Art. 15(1)(c) – the leak letter asks separately.
8. What amount of compensation is appropriate – 404ME suggests none; the person names a sum or asks for an offer. The BGH considered about EUR 100 justifiable only "in a case like the one in dispute"; compensation has no punitive function (CJEU C-687/21, C-741/21, C-590/22) (P22).
9. Whether the incident questions beyond Art. 15 and 34 must be answered – the letter asks for them as a request, not as a claim.
10. A leak alone does not prove inadequate security (CJEU C-340/21, C-687/21); the claim rests on the controller's burden of proof. Loss of control and fear must still be shown (C-200/23, C-590/22, C-526/24); an HIBP entry shows that a person was affected, not automatically a loss of control.
11. Whether someone who asks for access and later compensation after several leaks counts as a "series" that may indicate abuse (C-526/24) – separate letters and the "confirmed leak only" rule reduce, but do not exclude, that risk.
12. Two model letters could not be compared: Stiftung Warentest's text for the Facebook case (server error) and the Verbraucherzentrale leak letters, which are only produced by an interactive tool.

Comparison reports behind this mapping: German-language comparisons of the templates with the sources above, prepared on 30.11.2026 (proposals P1–P13) and, for the data-leak letters, on 01.12.2026 (P14–P24; all adopted). They are not part of this repository.
