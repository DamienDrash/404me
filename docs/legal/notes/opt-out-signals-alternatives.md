# Opt-out signals, consent management services (PIMS), registers and open/non-profit models as an alternative or complement to a data broker removal service (EU/DE, as of 30.11.2026)

Note: This is not legal advice. "[not retrieved]" means that the statement is based on the statutory text or general knowledge and was not checked against a retrieved source in this session. The report author should word these passages with corresponding caution.

## 1. Automated objection signals: Art. 21(5) GDPR, DNT, GPC, ADPC

### Takeaway
Art. 21(5) GDPR allows an objection "mittels automatisierter Verfahren, bei denen technische Spezifikationen verwendet werden" ("by automated means using technical specifications"), but only "im Zusammenhang mit der Nutzung von Diensten der Informationsgesellschaft" ("in the context of the use of information society services"). The only German judgment on this (LG Berlin 2023, DNT against LinkedIn) is not final and relies on the UWG (Act Against Unfair Competition). GPC and ADPC have no confirmed binding effect in the EU, and no supervisory authority has recognised them. For data brokers that obtain data offline or from third parties, a browser signal is of little help: it only reaches websites that the person visits themselves.

### Cited Findings
- Art. 21(5) GDPR: In the context of the use of information society services, and notwithstanding Directive 2002/58/EC, the data subject may exercise their right to object by automated means using technical specifications. — [EUR-Lex, Regulation (EU) 2016/679](https://eur-lex.europa.eu/eli/reg/2016/679/oj) [statutory text, not retrieved]
- Art. 21(2) GDPR gives an absolute right to object to direct marketing. Art. 21(1) concerns processing under Art. 6(1)(e)/(f) and leaves the controller the defence of "zwingender schutzwürdiger Gründe" ("compelling legitimate grounds"). For data brokers relying on legitimate interest, this is the relevant lever. — [EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj) [not retrieved]; on the dependence on the legal basis see also [Berjon, "Do not sell my European data"](https://berjon.com/gpc-under-the-gdpr/) (opinion piece by a non-lawyer)
- LG Berlin, judgment of 24.08.2023, ref. 16 O 420/19 (action by the vzbv against LinkedIn): LinkedIn's notice that it does not respond to Do-Not-Track signals was misleading within the meaning of the UWG. According to beck-aktuell: when users send a DNT signal, "widersprächen sie damit wirksam der Verarbeitung ihrer persönlichen Daten" ("they thereby effectively object to the processing of their personal data"). The judgment is not final. — [beck-aktuell](https://www.beck-aktuell.de/heute-im-recht/rechtsprechung/lg-berlin-do-not-track-signal-ist-wirksamer-widerspruch-gegen-nachverfolgung-2023-10-30); [vzbv](https://www.vzbv.de/urteile/gericht-untersagt-datenschutzverstoesse-von-linkedin); [vzbv EN](https://vzbv.de/en/court-prohibits-linkedins-data-privacy-infringements)
- The same judgment prohibited LinkedIn from presetting the "Sichtbarkeit des Profils" ("profile visibility") at initial registration. LinkedIn announced an appeal because the judgment related to an outdated version of the platform. — [vzbv EN](https://vzbv.de/en/court-prohibits-linkedins-data-privacy-infringements); [WBS Legal](https://www.wbs.legal/wettbewerbsrecht/linkedin-ignoriert-do-not-track-signal-ist-die-browserfunktion-rechtlich-irrelevant-70137/)
- GPC: At least four US states treat a GPC signal as a legally binding exercise of the opt-out right. According to the W3C explainer, no European supervisory authority has expressly taken the position that GPC is an Art. 21(5) objection. Some commentators argue that GPC has legal effect under the GDPR. — [W3C GPC Explainer](https://w3c.github.io/gpc/explainer.html); [privacycg Explainer](https://privacycg.github.io/gpc-spec/explainer)
- Zimmeck et al. (2025): GPC can be mapped onto the various legal bases of the GDPR. However, the authors see "friction" between the GPC specification and applicable EU data protection law. — [arXiv 2512.08856](https://arxiv.org/abs/2512.08856v1)
- IAPP guest article: GPC was developed for the US opt-out model; the specification has no opt-in. It is implemented on at least 385,000 websites. The author proposes reading GPC in the EU as a refusal or withdrawal of consent and as an objection to cross-context ad targeting. — [IAPP](https://iapp.org/news/a/can-we-solve-the-cookie-banner-problem-in-the-eu-)
- A vendor (CookieScript) claims that the CNIL and ICO "increasingly" regard GPC as a valid Art. 21 objection. I found no authority source for this; the statement is unconfirmed. — [CookieScript](https://cookie-script.com/privacy-laws/global-privacy-control-vs-do-not-track)
- ADPC (Advanced Data Protection Control) comes from noyb and the Sustainable Computing Lab at WU Vienna (2021). It expressly relies on Art. 21(5) GDPR and is more fine-grained than DNT/GPC: it conveys consent and objection per purpose. — [noyb](https://noyb.eu/node/282); [WU Wien](https://complex.wu.ac.at/nm/Advanced_Data_Protection_Control_Released)
- According to the GitHub specification, ADPC-Core does not itself determine the legal effect of a signal and does not replace substantive data protection requirements. — [GitHub Data-Protection-Control/ADPC](https://github.com/Data-Protection-Control/ADPC)
- One secondary source describes ADPC as a "European proposal without regulatory backing". — [SecurePrivacy](https://secureprivacy.ai/blog/comparing-browser-signals-dnt-vs-gpc-vs-adpc)
- In 2026 EDRi published a guide, "Privacy Signals – A Simple Guide". — [EDRi PDF](https://edri.org/wp-content/uploads/2026/06/Privacy_Signals_A_Simple_Guide.pdf) [content not retrieved]

### Inferences
- For a removal service targeting data brokers, a browser signal is only a side track. It only has effect towards websites that the user visits themselves ("information society services"). People-search and address brokers, however, mostly obtain their data from third-party sources. A removal service therefore remains dependent on individual requests under Art. 15/17/21.
- The LG Berlin judgment is an argument, but not a secure precedent: first instance, UWG context, not final.
- An open-source service could nevertheless ship GPC/ADPC in a browser extension. That would have low cost and signalling value, but uncertain legal effect.

### Gaps
- Whether the appeal proceedings (KG Berlin) against LG Berlin 16 O 420/19 have been decided or otherwise concluded could not be found.
- I found no official statement by the EDPB or the DSK (Data Protection Conference of German supervisory authorities) on GPC or DNT as an Art. 21(5) objection. The EDPB guidelines and the DSK guidance on telemedia (Orientierungshilfe Telemedien) were not specifically checked.

## 2. § 26 TDDDG and the Consent Management Ordinance (EinwV)

### Takeaway
The EinwV (Einwilligungsverwaltungsverordnung, Consent Management Ordinance) has applied since 01.04.2025. The BfDI (Federal Commissioner for Data Protection and Freedom of Information) recognises independent "Dienste zur Einwilligungsverwaltung" ("consent management services", PIMS), and only for consents under § 25 TDDDG (Telecommunications Digital Services Data Protection Act) (cookies, access to terminal equipment). Websites are not required to integrate such services. According to a secondary source (as of 04.09.2026), exactly one service is recognised: "Consenter". For data brokers that do not rely on the data subject's consent, the instrument is practically meaningless.

### Cited Findings
- Under § 26 TDDDG, recognition is granted to anyone who meets four requirements: (1) user-friendly and competition-compliant procedures; (2) no commercial self-interest in the consent or the managed data, and independence from interested companies; (3) purpose limitation to consent management; (4) a security concept. — [§ 26 TDDDG, gesetze-im-internet.de](https://www.gesetze-im-internet.de/ttdsg/__26.html); summarised at [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- The EinwV is dated 06.02.2025 (BGBl. 2025 I No. 32) and has applied since 01.04.2025. The BfDI is responsible for recognition (§ 8 EinwV); it informs the state supervisory authorities (§ 9). — [EinwV](https://www.gesetze-im-internet.de/einwv/BJNR0200B0025.html); [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- Further rules of the EinwV:
  - § 4(2): A renewed prompt to review the settings is permitted after one year at the earliest.
  - § 5: Users can switch free of charge to another recognised service and take their settings with them in machine-readable form.
  - § 13: The BfDI keeps a public register.
  - § 16: Recognition must be revoked if the requirements cease to be met.
  — [EinwV](https://www.gesetze-im-internet.de/einwv/BJNR0200B0025.html); [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- Obligations of websites:
  - Integrating a recognised service is voluntary (§ 18(1) EinwV).
  - Anyone who integrates one must take the end users' settings into account (§ 19(1)).
  - The provider remains responsible for the validity of consent under the GDPR (§ 1(2)).
  — [§ 18 EinwV](https://www.gesetze-im-internet.de/einwv/__18.html); [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- According to the register (as of 04.09.2026, secondary source), there is one recognised service: "Consenter" from Law & Innovation Technology GmbH, recognised on 17.10.2025. — [nexvyra.de referring to the BfDI register](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg). An undated IHK (Chamber of Industry and Commerce) page, by contrast, says that no service is listed yet; it is probably older. — [IHK Gera](https://www.ihk.de/gera/recht-und-steuern/aktuelles-rechtundsteuern/cookie-banner-6520800). A BfDI activity report bears the heading "Erster Dienst zur Einwilligungsverwaltung anerkannt" ("First consent management service recognised"). — [LfD Niedersachsen download](https://lfd.niedersachsen.de/download/213724) [snippet only]
- netzpolitik.org criticises the instrument under the title "Cookie-Manager: Ohne Pflicht zum Scheitern verurteilt" ("Cookie managers: doomed to fail without an obligation"). — [netzpolitik.org](https://netzpolitik.org/?p=502177) [title seen only]
- Official BfDI page: [BfDI consent management](https://www.bfdi.bund.de/DE/Fachthemen/Inhalte/Telefon-Internet/Einwilligungsverwaltung/Einwilligungsverwaltung.html) [not retrieved]

### Inferences
- A non-profit removal service could in theory have itself recognised as a § 26 service, because it has no commercial self-interest. But that would achieve nothing against data brokers: the scope is limited to § 25 TDDDG, integration is voluntary, and brokers generally process on the basis of Art. 6(1)(f), not on the basis of consent.

### Gaps
- I did not retrieve the BfDI register itself. Whether further services had been recognised by November 2026 is open.

## 3. Robinson lists, objection to advertising, population register, telephone directory

### Takeaway
Robinson lists are voluntary self-commitments without legal force. What is binding is the direct objection under Art. 21(2) GDPR to the individual company, and § 7 UWG. In the population register (Melderegister), disclosures to political parties and other recipients can be blocked by objection (§ 50(5) BMG, Federal Registration Act). The objection against address directory publishers, by contrast, ceased to exist in 2026 because § 50(3) BMG was repealed. The simple register information (einfache Melderegisterauskunft, § 44 BMG) cannot be blocked by objection, only through an information block in case of danger (Auskunftssperre, § 51 BMG). It is, however, excluded for advertising and address trading.

### Cited Findings
- DDV Robinson list (postal advertising): members undertake not to write to registered persons. Registration is valid for five years. — [utopia.de](https://utopia.de/ratgeber/robinsonliste-werbestopper/); [rechtecheck.de](https://rechtecheck.de/robinsonliste/)
- The I.D.I. Robinson list (I.D.I. Verbraucherschutz e.V.) also covers telephone, mobile, fax and email and is free of charge. According to I.D.I. itself, companies in Germany are not obliged to observe Robinson lists. — [rechtecheck.de](https://rechtecheck.de/robinsonliste/); [utopia.de](https://utopia.de/ratgeber/robinsonliste-so-hilft-sie-dir-bei-unerwuenschter-werbung-im-briefkasten_485422)
- The LfDI Baden-Württemberg (state data protection authority) recommends a direct objection to advertising under Art. 21(2) GDPR (with a template letter). Anyone who disregards it can be reported to the supervisory authority. The Bundesnetzagentur (Federal Network Agency) is responsible for telephone advertising. — [LfDI BW fact sheet 2020](https://www.baden-wuerttemberg.datenschutz.de/wp-content/uploads/2020/01/Merkblatt-LfDI-Was-Sie-gegen-unerwünschte-Werbung-tun-können-3-Aufl-Januar-2020.pdf); [Verbraucherzentrale Niedersachsen](https://www.verbraucherzentrale-niedersachsen.de/node/119836)
- § 7 UWG: telephone advertising to consumers requires prior express consent; email advertising generally requires consent (exception for existing customers, § 7(3)). — [§ 7 UWG](https://www.gesetze-im-internet.de/uwg_2004/__7.html) [not retrieved]
- § 44 BMG (simple register information): only surname, first names, doctoral degree, current addresses and, where applicable, the fact of death are disclosed. The information requires unambiguous identifiability and a declaration by the requester not to use the data for advertising or address trading (para. 3). Commercial use must be stated (paras. 1, 4). — [§ 44 BMG](https://www.gesetze-im-internet.de/bmg/__44.html)
- § 50 BMG: para. 3 (address directory publishers) is "(weggefallen)" ("(repealed)"). Para. 5 gives a right to object to disclosures under paras. 1 and 2 (political parties and voter groups before elections; para. 2 according to the statutory text: holders of elected office, press, broadcasting for age and wedding anniversaries). In the event of an objection, a disclosure block is set up free of charge. — [§ 50 BMG](https://www.gesetze-im-internet.de/bmg/__50.html)
- According to the City of Wiesbaden, the disclosure block for address directory publishers ceased to exist on 09.07.2026 through a bureaucracy reduction act. A fact sheet from Pasewalk dated February 2026 still lists it. — [Wiesbaden](https://www.wiesbaden.de/vv/produkte/34/Uebermittlungssperren); [Pasewalk](https://www.pasewalk.de/wp-content/uploads/2026/02/Erlaeuterungen-zu-den-Uebermittlungssperren.pdf)
- § 42(3) BMG: family members of members of religious communities under public law who are not themselves members can request a disclosure block (not for church tax purposes). — [§ 42 BMG](https://www.gesetze-im-internet.de/bmg/__42.html); [Kaiserslautern guidance](https://www.kaiserslautern.de/mb/themen/serviceportal/formulare/buergercenter/hinweise_auskunfts_uebermittlungssperre_neu.pdf)
- § 51 BMG information block: it requires facts giving rise to a danger to life, health, personal liberty or similar interests worthy of protection. It is limited to two years and can be extended. — [Kaiserslautern guidance](https://www.kaiserslautern.de/mb/themen/serviceportal/formulare/buergercenter/hinweise_auskunfts_uebermittlungssperre_neu.pdf) (the reference to "§ 50 Abs. 4" given there is probably an error; § 51(4) is meant)
- § 36(2) BMG (objection to disclosure to the Federal Office for Bundeswehr Personnel Management) and § 42 BMG are further grounds for blocking, but irrelevant for data brokers. — [gesetze-im-internet.de BMG](https://www.gesetze-im-internet.de/bmg/) [not retrieved]
- § 17 TDDDG governs entries in end-user directories (telephone directory, Das Örtliche): entry only at the subscriber's request; co-users only with their consent; free of charge. The entry is therefore opt-in, and a deletion request to the provider ends it. — [§ 17 TDDDG](https://www.gesetze-im-internet.de/ttdsg/__17.html); [lxgesetze](https://lxgesetze.de/tdddg/17)
- Objection to advertising via Deutsche Post (unaddressed mail/"Einwurf Information"): I did not retrieve a source on this.

### Inferences
- For a removal service it is worth cutting off sources as a precaution: information block in case of danger, objection under § 50(5) BMG, no telephone directory entry. This is useful, but does not replace removal at brokers. Since the repeal of § 50(3), the population registers no longer disclose to address directory publishers in any case.
- Because Robinson lists are not binding, they are at best an add-on. A service should rely on individual Art. 21(2) objections.

### Gaps
- The exact amending act for the repeal of § 50(3) BMG (BGBl. reference, entry into force 09.07.2026?) is not verified.
- The current Deutsche Post procedure (objection to advertising, "Keine Werbung" ("No advertising") stickers, case law) was not researched.

## 4. Data Governance Act (Regulation 2022/868) and Daten-Governance-Gesetz (DGG)

### Takeaway
The DGG (Daten-Governance-Gesetz, the German Data Governance Act implementing law) entered into force in 2026 (executed on 12.05.2026, BGBl. 2026 I No. 141). The Bundesnetzagentur is responsible for data intermediation services. In November 2026 it awarded the EU label for a data intermediation service for the first time. Data intermediation services, including those that help data subjects exercise their rights (Art. 10(b) DGA, Data Governance Act), and data cooperatives (Art. 2(15)) are subject to notification. They are subject to neutrality obligations, but do not determine whether representation in data subject rights is permitted. For that, the GDPR and the RDG remain decisive.

### Cited Findings
- The Bundesnetzagentur takes over "mit Inkrafttreten des Daten-Governance-Gesetzes (DGG) heute" ("with the entry into force of the Data Governance Act (DGG) today") (press release of 19.05.2026) supervision of data intermediation services and data altruism organisations. — [BNetzA press release 19.05.2026](https://bundesnetzagentur.de/SharedDocs/Pressemitteilungen/DE/2026/20260519_DGA.html)
- The DGG was executed on 12.05.2026 (BGBl. 2026 I No. 141). A BNetzA page refers to the "DGG vom 19. Mai 2026" ("DGG of 19 May 2026"); the dates therefore differ. — [gesetze-im-internet.de DGG](https://www.gesetze-im-internet.de/dgg/BJNR08D0A0026.html); [BNetzA DGA](https://www.bundesnetzagentur.de/dga)
- The BNetzA receives notifications from data intermediation services, reports them to the Commission and checks the requirements under Chapter III DGA. — [BNetzA data intermediation](https://bundesnetzagentur.de/DE/Fachthemen/Digitales/Daten/DGA/Datenvermittlung/start.html)
- In November 2026 the BNetzA awarded the first label "in der Union anerkannter Datenvermittlungsdienst" ("data intermediation service recognised in the Union"), to a company from Düsseldorf. — [BNetzA press release 16.11.2026](https://www.bundesnetzagentur.de/SharedDocs/Pressemitteilungen/DE/2026/20261116_DataAct.html) [snippet only]
- Legislative process: the government bill went to the Bundesrat in December 2025 as particularly urgent, because the implementation deadline had expired. — [BR-Drs. 767/25](https://dserver.bundestag.de/brd/2025/0767-25.pdf); [hib 20/2026](https://www.bundestag.de/presse/hib/kurzmeldungen-1136352)
- DGA statutory text [not retrieved]:
  - Art. 2(15) defines "data cooperatives" as data intermediation services offered by an organisational structure made up of data subjects, one-person undertakings or SMEs, which support their members, among other things, in exercising their rights under the GDPR.
  - Art. 10(b) covers services that bring data subjects together with data users, including "for the exercise of the rights of data subjects provided in Regulation (EU) 2016/679".
  - Art. 12 requires structural separation, prohibits use of the data for the provider's own purposes and establishes a fiduciary duty towards data subjects (Art. 12(m)).
  — [EUR-Lex Regulation 2022/868](https://eur-lex.europa.eu/eli/reg/2022/868/oj)

### Inferences
- The DGA aims at data sharing, not removal. A removal service that only sends data subject requests to brokers and does not intermediate data to data users probably does not fall under Art. 10. Whether the notification obligation applies depends on the design; this is unverified. A cooperative under Art. 2(15) would be a possible organisational form with neutrality and fiduciary duties, but does not confer any authorisation to provide legal services.

### Gaps
- There is no source on whether the BNetzA classifies removal services or data-subject-rights services as data intermediation services. The name of the first label holder is not verified.

## 5. EU Data Act (Regulation 2023/2854)

### Takeaway
The Data Act has applied since 12.09.2025. It mainly concerns data from connected products and related services (IoT), cloud switching and B2G access. In my assessment it is of little relevance for data broker removals.

### Cited Findings
- Applicability from 12.09.2025 and the focal points (Chapter II access to product data, Chapter VI cloud switching) follow from the statutory text; the Data Act leaves the GDPR unaffected (Art. 1(5)). — [EUR-Lex Regulation 2023/2854](https://eur-lex.europa.eu/eli/reg/2023/2854/oj) [not retrieved]
- The Digital Omnibus is to transfer parts of the DGA into the Data Act. — [continentalbrief.org](https://continentalbrief.org/digital-omnibus-gdpr-cookies-data-act-explained) [title seen only]

### Inferences
- The Data Act is irrelevant for a removal service. At most, an access claim to one's own device data would be conceivable; that is not a broker scenario.

### Gaps
- Not checked against primary sources in this session.

## 6. Digital Omnibus (Commission proposal Nov. 2025): status November 2026

### Takeaway
The Omnibus is a proposal, not law in force. The Council adopted its mandate on 21.10.2026. Parliament (ITRE/LIBE) does not yet have a position; a committee vote is expected around spring or Easter 2027. Trilogue negotiations have not begun. The proposed Art. 88b GDPR on machine-readable signals was deleted by the Council (June 2026) from its position; its fate will be decided in the trilogue.

### Cited Findings
- Art. 88b (Commission proposal): controllers must enable data subjects, via their online interfaces, to give, refuse and object to consent in an automated and machine-readable way. Browser providers (not SMEs) must provide the technical means (Art. 88b(6)). Media service providers within the meaning of the EMFA are exempt. The obligations apply 24 months after entry into force. — [Osborne Clarke](https://osborneclarke.com/insights/digital-omnibus-reshapes-eu-cookie-rules-leaves-banner-fatigue-largely-intact); [iubenda](https://www.iubenda.com/en/blog/browser-level-consent-signals-digital-omnibus/)
- In a position paper (Bertelsmann, lobby register), the provision is called "Art. 8a DSGVO (vormals Art. 88b)" ("Art. 8a GDPR (formerly Art. 88b)"). The numbering may therefore have changed in later drafts. — [Lobby register statement](https://www.lobbyregister.bundestag.de/media/ae/82/773739/Stellungnahme-Gutachten-SG2606090011.pdf)
- The Council removed Art. 88b from its position paper in June 2026 after lobbying by the media and advertising industry. Browser makers and a civil society coalition are calling for the provision to be kept. — [IAPP](https://iapp.org/news/a/can-we-solve-the-cookie-banner-problem-in-the-eu-)
- Coreper adopted the negotiating mandate on 21.10.2026 (doc. ST 14756/26). In Parliament, more than 1,750 amendments to the draft report of June 2026 have been tabled; the committee vote is expected around Easter or in spring 2027. The changes will take effect in 2028 at the earliest. Until then, the GDPR, the ePrivacy Directive and § 25 TDDDG apply unchanged. — [Obligara 23.11.2026](https://obligara.com/news/2026-11-23-digital-omnibus-gdpr-one-year); [dpoas.co.il](https://dpoas.co.il/blog/digital-omnibus-council-mandate-gdpr/); [Captain Compliance](https://captaincompliance.com/education/digital-omnibus-one-year-on-gdpr-reform-status-2027/) (all secondary sources)
- Points mentioned in connection with the Council mandate include a 96-hour deadline for reporting data breaches and fewer cookie banners; the sources differ in details. — [dpoas.co.il](https://dpoas.co.il/blog/digital-omnibus-council-mandate-gdpr/); [trueprivacy.io](https://trueprivacy.io/blog/gdpr-digital-omnibus-council-mandate)

### Inferences
- If Art. 88b/8a became law in the Commission's version, an automated objection signal would gain a clear legal basis. But again this only concerns online interfaces that the user visits themselves, not broker databases. Relevant from 2028 + 24 months at the earliest.
- The Commission proposal also contains changes to Art. 12(5) GDPR: controllers are to be able to refuse abusive access requests more easily. For automated bulk requests from a removal service, that would be a risk. [Not source-checked in this session; see Gaps.]

### Gaps
- I did not retrieve the exact wording of the proposed amendment to Art. 12(5) GDPR (abuse, access right for "other purposes than data protection") or the Council version of it. The primary source would be COM(2025) 837 at [digital-strategy.ec.europa.eu](https://digital-strategy.ec.europa.eu).
- No official EU source (Council/Parliament) retrieved; the status is based on law firm and specialist blogs.

## 7. Existing models: Datenanfragen.de, My Data Done Right, noyb, commercial services, consumer advice centres

### Takeaway
Datenanfragen.de e.V. is a non-profit association with an open-source generator and a moderated company database. The user sends the requests themselves; this keeps the association outside of representation. Commercial services such as Incogni rely on the GDPR/CCPA and act for customers; the exact power-of-attorney construction under EU law is barely documented publicly. The GDPR provides for representation by organisations only in Art. 80, and then for complaints and court actions, not for data subject requests.

### Cited Findings
- Datenanfragen.de e.V. is a non-profit association and operates the website and its translations. The generator produces requests with which users contact companies. The association moderates a database of companies in the EEA with data protection contacts and details of the request process. It is funded by donations and membership fees and is a member of the Initiative Transparente Zivilgesellschaft (Transparent Civil Society Initiative). It publishes the code on GitHub. The association's page says nothing about the RDG (Legal Services Act). — [datenanfragen.de/verein](https://www.datenanfragen.de/verein/)
- RDG framework: the RDG governs the authorisation to provide out-of-court legal services; supervision lies with the Federal Office of Justice. Legal tech offerings may be covered. — [RDG](https://www.gesetze-im-internet.de/rdg/); [WD 7-111/19 Bundestag](https://www.bundestag.de/resource/blob/654316/ad2c5f4740d04d817ba6f7b6f18074cf/WD-7-111-19-pdf-data.pdf); [vzbv expert opinion on legal tech 2023](https://www.vzbv.de/sites/default/files/2024-02/23-12-02_vzbv_Gutachten_Legal-Tech.pdf)
- Supplementary provisions [not retrieved]: § 6 RDG permits free legal services outside family relationships only under the guidance of a legally qualified person. § 7 RDG permits associations to provide legal services to their members within the scope of their statutory remit, likewise under guidance. — [RDG](https://www.gesetze-im-internet.de/rdg/)
- Incogni (owned by Surfshark) relies on the GDPR, CCPA and UK GDPR towards brokers. According to its own statement, its servers are located in Germany. — [Incogni About](https://incogni.com/about-us). In 2023 Incogni filed a complaint with the Dutch data protection authority against GfK, because GfK had allegedly ignored its customers' erasure requests. — [vpnoverview](https://vpnoverview.com/news/incogni-claims-gfk-group-is-ignoring-right-to-erasure-requests/); [adnkronos](https://www.adnkronos.com/incogni-takes-legal-action-against-gfk-group-for-ignoring-customers-right-to-be-forgotten-under-gdpr_3lu7fT4LUYfGijtveANFFC)
- Consumer Reports (US) finds that recipients have problems with requests from agents such as Incogni and Optery and that agents need an easier way to prove their authorisation. — [Consumer Reports](https://www.consumerreports.org/privacy/authorized-agents-plan-to-make-it-easier-to-delete-your-data-a8655835448)
- ADPC and complaints: noyb uses Art. 80 GDPR for representative complaints and actions. — [noyb](https://noyb.eu/node/282); [EUR-Lex GDPR Art. 80](https://eur-lex.europa.eu/eli/reg/2016/679/oj) [not retrieved]

### Inferences
- The Datenanfragen.de model (the user sends the request themselves; the association supplies templates and contact details) is the proven way for an open-source project to avoid RDG risks and liability as an authorised representative. It is, however, less automated than Incogni.
- A hybrid would be a local tool (client) that sends requests on the user's behalf from the user's own mailbox. Legally the user remains the sender; technically the process is automated.

### Gaps
- Not researched: My Data Done Right (Bits of Freedom), Mydatarequest, Mine, the EU power-of-attorney models of Optery and DeleteMe, and the template letters of the consumer advice centres (Verbraucherzentralen).
- I did not check whether there is case law on the validity of powers of attorney for GDPR requests (identity verification, Art. 12(6)).

## 8. US comparison: California Delete Act / DROP, authorized agents; EU counterpart

### Takeaway
Since 01.01.2026 California has operated a central state deletion platform (DROP). Since 01.08.2026 registered data brokers must query it at least every 45 days and process the requests; the first enforcement action came in August 2026. There is no comparable central deletion register in the EU or in Germany, and I found no concrete proposal for one. Even a registration obligation for data brokers is lacking.

### Cited Findings
- Since 01.01.2026 Californians can use DROP to demand deletion from all registered data brokers with a single request. — [CalPrivacy DROP](https://privacy.ca.gov/drop/); [CDT 01/2026](https://cdt.ca.gov/newsroom/2026/01/california-gives-residents-new-control-over-who-profits-from-their-personal-data/)
- From 01.08.2026 brokers must process DROP requests at least every 45 days. The consumer page states a deletion period of 90 days. — [CalPrivacy How DROP works](https://privacy.ca.gov/drop/how-drop-works); [CalPrivacy Blog 07/2026](https://privacy.ca.gov/2026/07/drop-data-broker-deletions-how-do-they-work/); [Malwarebytes 08/2026](https://www.malwarebytes.com/blog/news/2026/08/californians-can-tell-data-brokers-to-drop-their-information)
- By June 2026 more than 300,000 Californians had signed up, and the number of registered brokers reached a record (over 500 or over 600, depending on the page). — [CalPrivacy 06/2026](https://privacy.ca.gov/2026/06/privacy-momentum-builds-300000-californians-sign-up-for-drop-as-registered-data-brokers-hit-a-record-high/); [CalPrivacy Data brokers](https://privacy.ca.gov/data-brokers)
- The first enforcement action under the data broker law was directed against LocateSmarter (announcement of 13.08.2026). — [gov.ca.gov 13.08.2026](https://www.gov.ca.gov/2026/08/13/icymi-california-takes-historic-action-against-data-brokers/)
- CCPA "authorized agents": since 2020 consumers may engage agents. According to Consumer Reports, the agents want an easier proof of authorisation. — [Consumer Reports](https://www.consumerreports.org/privacy/authorized-agents-plan-to-make-it-easier-to-delete-your-data-a8655835448)
- Other states, such as Vermont with H.211 (2026), are examining DROP-like models; CalPrivacy has testified on this. — [Vermont Legislature Testimony 06.05.2026](https://legislature.vermont.gov/Documents/2026/Workgroups/Senate%20Economic%20Development/Bills/H.211/Witness%20Testimony/H.211~Maureen%20Mahoney~CalPrivacy%20Testimony%20~5-6-2026.pdf)

### Inferences
- An EU or German "zentrales Löschregister" ("central deletion register") would first need a registration obligation for data brokers, which does not exist in the GDPR or German law, and a statutory obligation to query it. Without legislation, an open-source or association project could only maintain a voluntary broker database, as Datenanfragen.de already does.

### Gaps
- I found no EU or German proposals for a central data broker register or deletion platform; I did not search specifically for them, and vzbv/Bundestag motions have not been checked.
