# Enforcement of GDPR deletion, objection and access rights against data brokers (DE/EU), with case law (as of 30 Nov 2026)

Not legal advice. Statements of GDPR article content cite the official text: [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj). Items marked **[unverified]** come from background knowledge and were not confirmed against a source in this session. They are also listed under Gaps.

## 1. Deletion, objection, restriction and keeping deleted data from coming back

### Takeaway
An objection to direct marketing under Art. 21(2)/(3) is absolute: no balancing is needed, and the data may not be used for marketing afterwards. The CJEU's Proximus ruling makes controllers pass erasure on through the chain of recipients (Art. 17(2), Art. 19, Arts. 5(2)/24). German practice and guidance from the DSK (Datenschutzkonferenz, the conference of German federal and state DPAs) generally allow a minimal suppression list (Werbesperrdatei) under Art. 6(1)(f) so the objection is honoured. That makes "delete but suppress" the right request pattern for a removal tool. No CJEU or BGH ruling squarely settles whether a suppression list is required or how far it may go.

### Cited Findings
- **Art. 17(1)** sets out the erasure grounds. The ones that matter for brokers are (b) consent withdrawn, (c) objection under Art. 21(1) with no overriding legitimate grounds, or any objection under Art. 21(2), and (d) unlawful processing. **Art. 17(2)**: a controller that has made data public must take "reasonable steps, including technical measures", taking account of available technology and cost, to inform other controllers processing the data. **Art. 17(3)** lists the exceptions (freedom of expression, legal obligation, legal claims and others). — [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj)
- **Art. 19**: the controller must notify each recipient of any erasure, rectification or restriction, unless that proves impossible or involves disproportionate effort, and must tell the data subject who those recipients are if asked. — [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj); [Solicitors Journal on Proximus](https://www.solicitorsjournal.com/sjarticle/data-protection-case-analysis-never-break-the-chain)
- **Art. 21(2)/(3)**: the data subject may object at any time to processing for direct marketing, including profiling related to it. After that the data "shall no longer be processed for such purposes", with no balancing test. **Art. 21(1)** covers objections to Art. 6(1)(e)/(f) processing generally: the controller must stop unless it shows compelling legitimate grounds. — [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj). A German regional chamber of commerce (IHK) guide adds that an objection must be honoured whatever its form (oral, written, email). — [IHK Schleswig-Holstein](https://www.ihk.de/schleswig-holstein/recht/recht-im-internet/umgang-mit-personenbezogenen-daten-zu-werbezwecken-1359766). Postal advertising is generally lawful until the recipient objects, and unlawful under Art. 21(2) after that. — [Dr. Datenschutz, address trading](https://www.dr-datenschutz.de/fachbeitraege/adresshandel-und-datenschutz/)
- **Art. 18** (restriction): applies while accuracy is contested, where processing is unlawful but the data subject asks for restriction instead of erasure, where the data are needed for legal claims, or while an Art. 21(1) objection is being checked. — [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj)
- **CJEU C-129/21 Proximus (27 Oct 2022, ECLI:EU:C:2022:833)**:
  - A subscriber asking to be removed from directories is exercising erasure rights.
  - The controller must take appropriate technical and organisational measures to tell the other directory providers it passed the data to, and the provider it received the data from, that consent was withdrawn.
  - Under Art. 17(2) it must take reasonable steps to inform search engine providers.
  - A DPA may order these steps.
  - Commentators disagree on which provision carries the duty to notify other providers: Arthur Cox points to Arts. 5(2)/24, Lexxion to Art. 17(2). — [Arthur Cox](https://www.arthurcox.com/knowledge/withdrawal-of-consent-what-steps-must-a-controller-take/); [Lexxion](https://lexxion.eu/en/?p=72395); [Helbing GDPR hub](https://www.thomashelbing.com/en/wissen/dsgvo-hub/rechtsprechung/1.4.24-eugh-proximus)
- **Suppression list (Werbesperrdatei / Sperrvermerk)**:
  - Practice literature treats keeping contact data in a suppression list as permissible under Art. 6(1)(f), as a necessary way of honouring the objection.
  - The DSK guidance on advertising (Orientierungshilfe Werbung, "guidance on advertising", Feb 2022) reportedly allows a limited suppression file for marketing based on legitimate interest, provided data subjects are told what it is for.
  - Some supervisory authorities have been reported as considering such files unlawful for email objections. — [Dr. Datenschutz, objections to direct marketing in practice](https://www.dr-datenschutz.de/der-werbewiderspruch-gegen-direktwerbung-in-der-praxis/); [Dr. Datenschutz, BGH on suppression files](https://www.dr-datenschutz.de/bgh-urteil-zur-einwilligung-bei-e-mail-werbung-und-das-anlegen-einer-sperrdatei/); [DSK guidance on advertising (OH Werbung), Feb 2022 (PDF)](https://datenschutzkonferenz-online.de/media/oh/OH-Werbung_Februar%202022_final.pdf); [IT-Recht Kanzlei](https://www.it-recht-kanzlei.de/werbewiderspruch-dsgvo-online-handel-voraussetzungen-muster.html)
  - The Baden-Württemberg DPA (LfDI BW) publishes a template objection letter and an information sheet on unwanted advertising. — [LfDI BW template](https://www.baden-wuerttemberg.datenschutz.de/wp-content/uploads/2020/01/Muster-LfDI-BW-Werbewiderspruch-Stand-13.01.2019.docx); [LfDI BW information sheet](https://www.baden-wuerttemberg.datenschutz.de/wp-content/uploads/2020/01/Merkblatt-LfDI-Was-Sie-gegen-unerwünschte-Werbung-tun-können-3-Aufl-Januar-2020.pdf)
- **CJEU C-655/23 Quirin Privatbank (4 Sep 2025)**: the GDPR, including Arts. 17, 18 and 79, gives no free-standing preventive injunction (Unterlassungsanspruch). Member states may provide one under national law, and an injunction does not reduce Art. 82 damages. — [Freshfields](https://riskandcompliance.freshfields.com/post/102l4su/latest-cjeu-ruling-in-the-quirin-case-a-closer-look-at-non-material-damages-clai); [A&O Shearman](https://www.aoshearman.com/en/insights/ao-shearman-on-data/cjeu-clarifies-injunctive-relief-and-non-material-damages-under-the-gdpr); [Reed Smith](https://www.reedsmith.com/our-insights/blogs/viewpoints/102lq1z/ecj-tightens-rules-on-gdpr-injunctions-and-damages/)
  - In Germany, therefore, protection against re-collection or re-publication by a broker rests on §§ 823, 1004 BGB (German Civil Code, Bürgerliches Gesetzbuch; § 1004 applied by analogy), which require a risk of repetition (Wiederholungsgefahr), and not on Art. 17. — [LTO on BGH VI ZR 144/23](https://www.lto.de/recht/nachrichten/n/vizr14423-bgh-dsgvo-nicht-abschliessend-personenbezogene-daten-eugh); [otto-schmidt, 14 Sep 2026](https://www.otto-schmidt.de/news/wirtschaftsrecht/online-shop-unterlassungsanspruch-hinsichtlich-der-ubermittlung-personenbezogener-daten-nach-nationalem-recht-2026-09-14.html)

### Inferences
- For a removal tool, the best request combines:
  - an Art. 21(2) objection, which is absolute for marketing and also triggers Art. 17(1)(c);
  - an Art. 17 erasure request;
  - an explicit request to keep only a minimal suppression entry (for example a hashed name and address) so the person is not re-imported from list rentals;
  - a request to notify recipients under Art. 19 and to disclose them.
- Explicitly allowing the suppression entry removes the broker's usual excuse ("we deleted you, so we can't recognise you when you're re-imported").
- If data reappear after confirmed deletion, that is evidence of a risk of repetition, which supports a civil injunction under § 1004 BGB (analogous) in Germany.

### Gaps
- I found no CJEU or BGH ruling that explicitly requires or approves a suppression list after Art. 17 erasure. The status rests on DSK guidance and practice, and authorities differ for email.
- I did not read the full text of the DSK guidance on advertising (Orientierungshilfe Werbung) in this session.
- I did not read the full BGH VI ZR 144/23 judgment. The case number and holding ("GDPR does not regulate injunctions exhaustively") come from the LTO URL and headline only. The date is unverified.

## 2. Deadlines and repeated or excessive requests

### Takeaway
Controllers have one month to act (Art. 12(3)), extendable by two further months with reasons given within the first month. Refusing a request as "excessive" is an exception that must be read narrowly. Since C-416/23 (complaints to DPAs) and C-526/24 Brillen Rottler (access requests, 19 Mar 2026), sheer volume is not enough: the controller must prove abusive intent. Volume and a pattern of follow-up damages claims count as evidence.

### Cited Findings
- **Art. 12(3)**: the controller must provide information on the action taken without undue delay and in any event within one month of receipt. This can be extended by two further months where necessary, given the complexity and number of requests, if the data subject is told of the extension and the reasons within the first month. **Art. 12(4)**: if the controller does not act, it must say so within one month and point to the right to complain and to a judicial remedy. **Art. 12(5)**: actions are free of charge. For manifestly unfounded or excessive requests, "in particular because of their repetitive character", the controller may charge a reasonable fee or refuse, and bears the burden of proof. **Art. 12(6)**: the controller may ask for additional identifying information if it has reasonable doubts. — [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj)
- **CJEU C-416/23 Österreichische Datenschutzbehörde (9 Jan 2025, ECLI:EU:C:2025:3)**, on Art. 57(4), i.e. requests to supervisory authorities:
  - The number of complaints alone does not make requests "excessive". The authority must prove abusive intent.
  - It may choose, with reasons, between a fee and a refusal, and the choice must be appropriate, necessary and proportionate. A fee may be the sensible first step.
  - The facts: 77 complaints over about 20 months. — [EUR-Lex C/2025/1202](https://eur-lex.europa.eu/eli/C/2025/1202/oj/eng); [noyb PDF of judgment](https://noyb.eu/sites/default/files/2025-01/C-0416-2023-EN.pdf); [Hunton](https://www.hunton.com/privacy-and-cybersecurity-law-blog/cjeu-rules-on-excessive-requests); [Arthur Cox](https://www.arthurcox.com/knowledge/manifestly-excessive-requests-under-the-gdpr-numbers-alone-are-not-enough/)
- **CJEU C-526/24 Brillen Rottler (4th Chamber, 19 Mar 2026; reference from AG Arnsberg)**:
  - Even a *first* access request can be "excessive" under Art. 12(5). Repetition is only an example, so the test is qualitative.
  - Abuse means formally meeting the Art. 15 conditions but with abusive intent, e.g. making the request to artificially create the conditions for an advantage (damages) rather than to assert data protection rights.
  - Art. 12(5) must be read restrictively. The controller may rely on it only exceptionally and must prove abusive intent in light of all circumstances. Many access requests followed by damages claims against various controllers may be taken into account.
  - Art. 82(1) covers damage caused solely by an infringement of the access right; it is not limited to "processing".
  - Non-material damage includes loss of control or uncertainty about whether data were processed, if actually suffered. The causal link is broken where the data subject handed over the data in order to manufacture the claim. — [CJEU Monthly Case-Law Digest March 2026, pp. 13–14 (PDF)](https://curia.europa.eu/site/upload/docs/application/pdf/2026-04/monthly_case-law_digest_-_march_2026.pdf); [CURIA case page](https://curia.europa.eu/site/jcms/p1_1000081642/en/judgment-of-the-court-in-case-c-526/24)

### Inferences
- A tool that sends many requests on behalf of one person to many brokers is not "excessive" by volume alone. Each request has a genuine data protection purpose (removal).
- The risk of an abuse finding rises if the tool or its users pair requests with automated damages demands. The design should keep damages claims separate and optional, and should record the removal purpose in each request.
- Repeat requests to the same broker should be spaced out and justified, for example "data reappeared on [date]". That gives the controller a reason to act and keeps clear of the "repetitive character" wording.

### Gaps
- I did not find German case law applying C-526/24 to automated or bulk request services.
- Whether a request sent by an agent or tool is valid without the person's own signature or identification is not covered here. It depends on Art. 12(6) and national agency law, and needs separate research.

## 3. Data brokers' legal basis and case law on credit agencies

### Takeaway
Since the GDPR, address trading has to rest on Art. 6(1)(f), and the old "list privilege" (Listenprivileg) in § 28 BDSG (Federal Data Protection Act, Bundesdatenschutzgesetz, old version) is gone. KNLTB (C-621/22) confirms that purely commercial interests, including selling data for marketing, can count as legitimate in principle, but strict necessity and balancing apply. SCHUFA C-26/22 and C-64/22 limit how long credit agencies may keep data taken from public registers.

### Cited Findings
- Under the GDPR the Listenprivileg was dropped. The central legal basis for marketing use is legitimate interest under Art. 6(1)(f), as Deutsche Post itself notes in a customer document. — [Deutsche Post supplementary GDPR information (PDF)](https://deutschepost.de/dam/jcr:b92440bb-6460-4205-93dd-0840db472dd0/dp-ddp-Zusatzinfo-Datenschutzkonforme-Adressloesungen-DSGVO.pdf). Commentators argue that some address-broker practices can no longer be justified on that basis. — [Dr. Datenschutz, legitimate interest in address trading](https://www.dr-datenschutz.de/berechtigtes-interesse-an-adresshandel-und-werbung/)
- **CJEU C-621/22 KNLTB (4 Oct 2024)**:
  - The Dutch DPA had fined KNLTB €525,000 for selling member data to sponsors (TennisDirect and the Dutch lottery NLO) without consent.
  - A purely commercial interest can be a legitimate interest, subject to the three-step test from C-252/21 Meta and C-26/22 SCHUFA: legitimate interest, strict necessity, balancing.
  - The Court signalled doubts about necessity and suggested less intrusive means such as asking for consent.
  - The case went back to the Amsterdam District Court. — [Simmons & Simmons](https://www.simmons-simmons.com/en/publications/cm24w8v4x00uiuc6c21tsbdel/ecj-rules-on-commercial-interests-as-legitimate-interest); [Hogan Lovells](https://prod.hoganlovells.com/en/publications/cjeu-clears-the-air-dutch-dpas-interpretation-of-legitimate-interests-is-too-strict); [CMS NL](https://cms.law/en/nld/legal-updates/european-court-overrules-dutch-data-protection-authority-a-purely-commercial-interest-can-constitute-a-lawful-basis-for-the-processing-of-personal); [Judgment PDF (Greek DPA mirror)](https://collab.dpa.gr/wp-content/uploads/2024/10/CJEU_C%E2%80%91621.22-Koninklijke-Nederlandse-Lawn-Tennisbond_en.pdf)
- **CJEU joined cases C-26/22 and C-64/22 SCHUFA (Restschuldbefreiung, 7 Dec 2023, 1st Chamber; reference from VG Wiesbaden)**:
  - Credit agencies may not keep data on discharge of residual debt (Restschuldbefreiung) taken from the public insolvency register for longer than the register itself keeps them.
  - The applicants had complained to the Hessian DPA (HBDI) and then sued.
  - The judgment is also central for Art. 77/78 (see section 4). — [CURIA](https://curia.europa.eu/jcms/jcms/p1_4213242/en); [EUR-Lex C/2024/917](https://eur-lex.europa.eu/eli/C/2024/917/oj/eng); [vzbv](https://www.vzbv.de/urteile/zur-datenspeicherung-durch-die-schufa); [SCL](https://scl.org/?p=8180)
- **CJEU C-634/21 SCHUFA Scoring (same day, 7 Dec 2023)**: automated generation of a probability value (a score) on which third parties decisively rely is an "automated decision" under Art. 22. — [IAPP](https://iapp.org/news/a/key-takeaways-from-the-cjeus-recent-automated-decision-making-rulings); [Taylor Wessing](https://www.taylorwessing.com/en/insights-and-events/insights/2023/12/schufa)

### Inferences
- Brokers that sell address lists for marketing have to pass the KNLTB test. An absolute Art. 21(2) objection takes away their legal basis for that person entirely, which is why the objection is the strongest lever.
- Credit agencies (Auskunfteien) are a different case: they claim creditor protection interests and Art. 21(1) balancing applies. Requests to them should rely on accuracy (Art. 16), storage limits (C-26/22 logic) and access.

### Gaps
- **C-252/21 Meta v Bundeskartellamt (4 Jul 2023)** [unverified date/details]: established that Art. 6(1)(f) needs strict necessity and that the user's reasonable expectations matter. Cited here only through the KNLTB commentary above.
- BGH rulings on credit agencies after C-26/22 (e.g. on SCHUFA storage periods or positive data (Positivdaten)) were not verified in this session.
- I found no German fines against named address brokers (Deutsche Post Direkt, AZ Direct, Schober) in this session. The searches turned up only general rules. The enforcement tracker and state DPA annual reports should be checked directly.

## 4. Remedies: complaint, court action, damages, injunctions, representative actions

### Takeaway
There are three routes:
- a **free complaint to a DPA** (Art. 77), with a court action against the DPA if it stays inactive (Art. 78(2));
- a **civil action against the controller** (Art. 79) for erasure or access;
- **Art. 82 damages** for non-material harm. The BGH sets about €100 as the baseline for bare loss of control. C-526/24 now confirms that a refusal of access alone can ground damages.

Injunctions in Germany run through §§ 823/1004 BGB after C-655/23. Consumer associations can sue over GDPR breaches (C-319/20, C-757/22).

### Cited Findings
- **Art. 77**: every data subject may lodge a complaint, in particular in the member state of habitual residence, place of work or place of the alleged infringement. **Art. 78(2)**: if the authority does not handle the complaint or does not inform the complainant within three months, the complainant may take it to court. **Art. 79**: direct judicial remedy against controller or processor. **Art. 80**: representation by not-for-profit bodies, and under Art. 80(2) action without a mandate where member state law allows it. **Art. 57(3)**: the authority's tasks are free of charge for the data subject. — [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj)
- A complaint needs no particular form and has no deadline. The competent body is usually the state DPA where the company has its seat. The EDPB publishes a template complaint form. — [Dr. Datenschutz, complaints to the supervisory authority](https://www.dr-datenschutz.de/datenschutzbeschwerde-bei-der-aufsichtsbehoerde/); [EDPB template complaint form (DE)](https://edpb.europa.eu/system/files/2024-05/edpb_20230620_templatecomplaintform_de.pdf); [EDPB "File a complaint" (DE)](https://www.edpb.europa.eu/contact/file-a-complaint_de)
- **C-26/22 and C-64/22**: the case arose from complainants who went to court against the Land Hessen after the HBDI refused to act. It is widely cited for the rule that a DPA decision on a complaint is legally binding and subject to full judicial review. — [CURIA](https://curia.europa.eu/jcms/jcms/p1_4213242/en) (the full-review point is **[unverified]** in this session; the case facts are confirmed)
- **C-768/21 Land Hessen**: asked whether a DPA must always use corrective powers under Art. 58(2) once it finds an infringement. The AG opinion was given on 6 Jun 2024. The judgment date is given as 26 Sep 2024 (ECLI:EU:C:2024:785) by one source and 28 Nov 2024 by EDPS slides. — [EDPS case law slides](https://www.edps.europa.eu/system/files/2024-12/55th_edps-dpos_meeting_27_nov_2024_-_case_law_en.pdf); [Austrian Parliament](https://www.parlament.gv.at/gegenstand/XXVII/EU/199611). Holding **[unverified]**: the DPA is not obliged to impose a fine or other corrective measure where that is not appropriate, necessary and proportionate to remedy the shortcoming.
- **Art. 82 damages**:
  - **C-300/21 Österreichische Post (4 May 2023)** [unverified details]: an infringement alone is not enough, but there is no de minimis threshold.
  - **C-655/23 (4 Sep 2025)**: negative feelings such as worry, anger, or the sense of having lost control can be non-material damage. — [heise](https://heise.de/-10632233)
  - **BGH VI ZR 10/24 (18 Nov 2024)**, the first BGH ruling under the new Leitentscheidungsverfahren (a lead-ruling procedure for mass litigation), in the Facebook scraping case: bare, proven loss of control is non-material damage. Around €100 is acceptable for bare loss of control (the claim was €1,000). Hypothetical risk is not enough. The case went back to OLG Köln. — [beck-aktuell](https://www.beck-aktuell.de/daily/meldung/detail/bgh-vizr1024-scraping-datenschutzvorfall-schadensersatz); [CMS](https://cms.law/de/deu/legal-updates/update-bgh-entscheidung-zum-dsgvo-schadensersatz); [vzbv](https://www.vzbv.de/urteile/zum-immateriellen-schadensersatz-bei-dsgvo-verstoessen)
  - **BGH VI ZR 97/22 (23 Jun 2026, Quirin after the CJEU ruling)**: Art. 82 non-material damages granted in principle, with the amount sent back to OLG Frankfurt. The injunction was refused for lack of a risk of repetition. — [beck-aktuell](https://www.beck-aktuell.de/heute-im-recht/rechtsprechung/bgh-vizr9722-datenschutz-bewerbung-dsgvo-schadensersatz-2026-07-21); [LTO](https://www.lto.de/recht/nachrichten/n/bgh-vizr9722-immaterieller-schadensersatz-82-dsgvo-xing)
  - **C-526/24 (19 Mar 2026)**: an infringement of Art. 15 alone can ground Art. 82 damages (see section 2). — [CJEU Digest March 2026](https://curia.europa.eu/site/upload/docs/application/pdf/2026-04/monthly_case-law_digest_-_march_2026.pdf)
  - In published German cases on access-related damages, awards have ranged from about €500 to €10,000. — [CMS, the access right as a liability trap](https://cms.law/de/deu/legal-updates/art.-82-dsgvo-haftungsfalle-datenschutzrechtlicher-auskunftsanspruch)
- **Representative actions**:
  - **C-757/22 Meta v vzbv (11 Jul 2024)**: a consumer association may sue over breaches of the GDPR information obligations (Arts. 12–14), building on C-319/20 (28 Apr 2022). — [heise](https://heise.de/-9798374); [vzbv](https://vzbv.de/en/data-protection-violations-meta-and-co-ecj-confirms-extensive-right-consumer-organisations-take); [dejure](https://dejure.org/dienste/vernetzung/rechtsprechung?Text=C-757%2F22)

### Inferences
- **Escalation ladder for the tool**:
  1. Request (Art. 15/17/21).
  2. Reminder after one month (Art. 12(3)).
  3. DPA complaint (Art. 77) using the EDPB or state DPA form, attaching the request and proof of delivery.
  4. After three months without a decision, a note on Art. 78(2).
  5. Optionally, a civil action (Art. 79, or § 1004 BGB analogous for injunctions) or a referral to consumer associations.
- **Damages as leverage**: around €100 for loss of control is small but real. C-526/24 makes access refusals claimable. Abusive patterns break the causal link, so the tool should not monetise claims automatically.

### Gaps
- **German procedural rules** [unverified]:
  - **UKlaG** (Injunctions Act, Unterlassungsklagengesetz): data protection rules count as consumer protection laws under § 2(2) sentence 1 no. 13 UKlaG (current numbering; older sources cite no. 11).
  - **VDuG** (Consumer Rights Enforcement Act, Verbraucherrechtedurchsetzungsgesetz): the redress action (Abhilfeklage) has been available since 13 Oct 2023.
  - The model declaratory action (Musterfeststellungsklage) was replaced by the VDuG.
  - Typical amounts in dispute (Streitwerte), for example €5,000 for access or injunction claims, vary by court.
  - Legal expenses insurance often excludes or caps data protection matters.
- No dedicated data protection arbitration body (Schlichtungsstelle) was found. The general consumer arbitration bodies under the VSBG (Consumer Dispute Resolution Act, Verbraucherstreitbeilegungsgesetz) may apply.
- Typical DPA processing times in Germany were not found.

## 5. Enforcement at scale: bulk and template complaints, tools, statistics

### Takeaway
DPAs accept complaints in any form, including templates, and the EDPB publishes a standard form. noyb has shown that template mass complaints work (101 Google Analytics complaints led to decisions in AT, FR, IT). C-416/23 protects high-volume complainants unless the authority proves abusive intent. Reliable German statistics on fines specifically for ignored data subject requests were not found.

### Cited Findings
- noyb's "101 complaints" (2020) were template complaints about EU-US transfers (Google Analytics and Facebook). They produced decisions, for example from the Austrian DSB declaring Google Analytics use unlawful, followed by the French and Italian authorities. — [noyb Annual Report 2022 (DE)](https://noyb.eu/sites/default/files/2023-08/Annual_Report_2022_DE.pdf); [noyb Annual Report 2021 (DE)](https://noyb.eu/sites/default/files/2022-12/Annual%20Report_2021_DE.pdf)
- noyb continues to file access-request complaints, for example against TikTok in Dec 2025 and against Bumble in 2025. In 2019 it filed access complaints against Amazon, Apple, Netflix and others. — [noyb TikTok access complaint](https://noyb.eu/sites/default/files/2025-12/TikTok%20Access%20request%20complaint_DE_geschw%C3%A4rzt.pdf); [TechCrunch 2019](https://techcrunch.com/2019/01/18/privacy-campaigner-schrems-slaps-amazon-apple-netflix-others-with-gdpr-data-access-complaints)
- Authority tools: DPAs may use Art. 58(2) measures (warnings, orders) and Art. 83 fines. The Brandenburg DPA reported that ignoring its advice in the same matter can lead to a fine on a repeat infringement. — [Dr. Datenschutz, LDA Brandenburg](https://www.dr-datenschutz.de/lda-brandenburg-beschaeftigt-sich-mit-dem-auskunftsanspruch/)
- The Hamburg DPA's 2024 annual report has a chapter on late answers to access requests (p. 139) and complaint statistics (p. 212). — [HmbBfDI 33rd activity report 2024](https://epub.sub.uni-hamburg.de/epub/volltexte/2025/185585/pdf/33._Taetigkeitsbericht_Datenschutz_2024_web.pdf)
- The CMS GDPR Enforcement Tracker Report 2025 summarises fines by category. — [CMS ETR 2025](https://cms.law/de/deu/publication/gdpr-enforcement-tracker-report-2025/executive-summary)

### Inferences
- The tool can generate a complaint pre-filled from the request log (dates, recipient, proof of sending, no answer) in the structure of the EDPB template. It should send it to the state DPA at the broker's seat, or to the user's home-state DPA under Art. 77. The DPA can forward it internally.
- Each complaint should be individual: one person, one broker, one specific failure. Identical bulk filings by one person against the same controller invite an "abusive intent" argument and should be avoided.

### Gaps
- Searches did not surface **datenanfragen.de** (operator: Datenanfragen.de e.V.) or its complaint generator. Its features and DPA reception need checking directly on datenanfragen.de [unverified].
- No figures were found for German fines specifically for unanswered Art. 15/17/21 requests, and no published fines against named German address brokers.

## 6. Cross-border: brokers outside the EU, and the US comparison

### Takeaway
The GDPR applies to non-EU brokers that monitor the behaviour of people in the EU or offer them services (Art. 3(2)). Such brokers must appoint an EU representative (Art. 27). In practice, enforcing against US people-search sites is very hard. California's DROP is a working one-stop deletion mechanism with no EU equivalent.

### Cited Findings
- **Art. 3(2)**: the GDPR applies to controllers outside the EU that process data of people in the EU when (a) offering them goods or services or (b) monitoring their behaviour within the EU. **Art. 27**: such controllers must designate a representative in the EU in writing, with limited exceptions for occasional, low-risk processing. — [GDPR, EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj)
- **California Delete Act / DROP**:
  - Consumers could submit one deletion request to all registered brokers from 1 Jan 2026.
  - From 1 Aug 2026 brokers must pull and process DROP requests at least every 45 days and pay an access fee. Results are reported within up to 90 days.
  - More than 500,000 Californians had used DROP by 25 Aug 2026.
  - The first enforcement action under the law, against LocateSmarter, was announced on 13 Aug 2026. — [CalPrivacy DROP for brokers](https://privacy.ca.gov/drop-for-data-brokers/); [How DROP works](https://privacy.ca.gov/drop/how-drop-works); [Governor's office, 13 Aug 2026](https://www.gov.ca.gov/2026/08/13/icymi-california-takes-historic-action-against-data-brokers/); [EPIC](https://epic.org/?p=48000); [IAPP](https://iapp.org/news/a/calprivacy-unpacks-drop-updates-on-consumer-participation-upcoming-enforcement)

### Inferences
- **For US people-search sites**:
  - Check for an Art. 27 representative. A missing one is itself an infringement that can be reported to a DPA.
  - Use the site's own opt-out form as the practical route. A DPA complaint is mostly symbolic unless the broker has an EU establishment.
  - Whether Art. 3(2)(b) "monitoring" applies to a US site that only aggregates public records is contestable.

### Gaps
- No case law or DPA decision on enforcing against non-EU people-search sites was verified.
- The CCPA authorized-agent rules were not researched in this session.
