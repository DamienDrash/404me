# Opt-out-Signale, Einwilligungsverwaltung, Register und offene/gemeinnützige Modelle als Alternative oder Ergänzung zu einem Datenbroker-Löschdienst (EU/DE, Stand 30.11.2026)

Hinweis: Das ist keine Rechtsberatung. "[nicht abgerufen]" bedeutet, dass die Aussage auf Normtext oder Allgemeinwissen beruht und in dieser Sitzung nicht gegen eine abgerufene Quelle geprüft wurde. Der Berichtsautor sollte diese Stellen entsprechend vorsichtig formulieren.

## 1. Automatisierte Widerspruchssignale: Art. 21(5) DSGVO, DNT, GPC, ADPC

### Takeaway
Art. 21(5) DSGVO erlaubt einen Widerspruch "mittels automatisierter Verfahren, bei denen technische Spezifikationen verwendet werden", aber nur "im Zusammenhang mit der Nutzung von Diensten der Informationsgesellschaft". Das einzige deutsche Urteil dazu (LG Berlin 2023, DNT gegen LinkedIn) ist nicht rechtskräftig und stützt sich auf das UWG. GPC und ADPC haben in der EU keine bestätigte bindende Wirkung, und keine Aufsichtsbehörde hat sie anerkannt. Für Datenbroker, die Daten offline oder von Dritten beziehen, hilft ein Browsersignal kaum: Es erreicht nur Websites, die die Person selbst besucht.

### Cited Findings
- Art. 21(5) DSGVO: Im Zusammenhang mit Diensten der Informationsgesellschaft kann die betroffene Person ihr Widerspruchsrecht ungeachtet der RL 2002/58/EG mittels automatisierter Verfahren ausüben, bei denen technische Spezifikationen verwendet werden. — [EUR-Lex, VO (EU) 2016/679](https://eur-lex.europa.eu/eli/reg/2016/679/oj) [Normtext, nicht abgerufen]
- Art. 21(2) DSGVO gibt ein absolutes Widerspruchsrecht gegen Direktwerbung. Art. 21(1) betrifft Verarbeitung nach Art. 6(1)(e)/(f) und lässt dem Verantwortlichen den Einwand "zwingender schutzwürdiger Gründe". Für Datenbroker, die sich auf berechtigtes Interesse stützen, ist das der relevante Hebel. — [EUR-Lex](https://eur-lex.europa.eu/eli/reg/2016/679/oj) [nicht abgerufen]; zur Abhängigkeit von der Rechtsgrundlage siehe auch [Berjon, "Do not sell my European data"](https://berjon.com/gpc-under-the-gdpr/) (Meinungsbeitrag eines Nicht-Juristen)
- LG Berlin, Urteil vom 24.08.2023, Az. 16 O 420/19 (Klage des vzbv gegen LinkedIn): LinkedIns Hinweis, man reagiere nicht auf Do-Not-Track-Signale, war irreführend im Sinne des UWG. Laut beck-aktuell: Wenn Nutzer ein DNT-Signal senden, "widersprächen sie damit wirksam der Verarbeitung ihrer persönlichen Daten". Das Urteil ist nicht rechtskräftig. — [beck-aktuell](https://www.beck-aktuell.de/heute-im-recht/rechtsprechung/lg-berlin-do-not-track-signal-ist-wirksamer-widerspruch-gegen-nachverfolgung-2023-10-30); [vzbv](https://www.vzbv.de/urteile/gericht-untersagt-datenschutzverstoesse-von-linkedin); [vzbv EN](https://vzbv.de/en/court-prohibits-linkedins-data-privacy-infringements)
- Dasselbe Urteil untersagte LinkedIn, die "Sichtbarkeit des Profils" bei der Erstanmeldung voreinzustellen. LinkedIn kündigte Berufung an, weil sich das Urteil auf eine veraltete Plattformversion beziehe. — [vzbv EN](https://vzbv.de/en/court-prohibits-linkedins-data-privacy-infringements); [WBS Legal](https://www.wbs.legal/wettbewerbsrecht/linkedin-ignoriert-do-not-track-signal-ist-die-browserfunktion-rechtlich-irrelevant-70137/)
- GPC: Mindestens vier US-Bundesstaaten werten ein GPC-Signal als rechtlich bindende Ausübung des Opt-out-Rechts. Laut W3C-Explainer hat keine europäische Aufsichtsbehörde ausdrücklich vertreten, dass GPC ein Art.-21(5)-Widerspruch ist. Einige Kommentatoren argumentieren, GPC habe Rechtswirkung nach der DSGVO. — [W3C GPC Explainer](https://w3c.github.io/gpc/explainer.html); [privacycg Explainer](https://privacycg.github.io/gpc-spec/explainer)
- Zimmeck et al. (2025): GPC lässt sich auf die verschiedenen Rechtsgrundlagen der DSGVO abbilden. Die Autoren sehen aber "friction" zwischen der GPC-Spezifikation und dem geltenden EU-Datenschutzrecht. — [arXiv 2512.08856](https://arxiv.org/abs/2512.08856v1)
- IAPP-Gastbeitrag: GPC wurde für das US-Opt-out-Modell entwickelt, die Spezifikation kennt kein Opt-in. Es ist auf mindestens 385.000 Websites implementiert. Der Autor schlägt vor, GPC in der EU als Ablehnung bzw. Widerruf der Einwilligung und als Widerspruch gegen kontextübergreifendes Ad-Targeting zu lesen. — [IAPP](https://iapp.org/news/a/can-we-solve-the-cookie-banner-problem-in-the-eu-)
- Ein Hersteller (CookieScript) behauptet, CNIL und ICO sähen GPC "zunehmend" als gültigen Art.-21-Widerspruch. Ich habe dafür keine Behördenquelle gefunden; die Aussage ist unbestätigt. — [CookieScript](https://cookie-script.com/privacy-laws/global-privacy-control-vs-do-not-track)
- ADPC (Advanced Data Protection Control) stammt von noyb und dem Sustainable Computing Lab der WU Wien (2021). Es stützt sich ausdrücklich auf Art. 21(5) DSGVO und ist feiner abgestuft als DNT/GPC: Es transportiert Einwilligung und Widerspruch pro Zweck. — [noyb](https://noyb.eu/node/282); [WU Wien](https://complex.wu.ac.at/nm/Advanced_Data_Protection_Control_Released)
- Laut GitHub-Spezifikation legt ADPC-Core die Rechtswirkung eines Signals nicht selbst fest und ersetzt keine materiellen Datenschutzanforderungen. — [GitHub Data-Protection-Control/ADPC](https://github.com/Data-Protection-Control/ADPC)
- Eine Sekundärquelle beschreibt ADPC als "European proposal without regulatory backing". — [SecurePrivacy](https://secureprivacy.ai/blog/comparing-browser-signals-dnt-vs-gpc-vs-adpc)
- EDRi hat 2026 einen Leitfaden "Privacy Signals – A Simple Guide" veröffentlicht. — [EDRi PDF](https://edri.org/wp-content/uploads/2026/06/Privacy_Signals_A_Simple_Guide.pdf) [Inhalt nicht abgerufen]

### Inferences
- Für einen Löschdienst gegen Datenbroker ist ein Browsersignal nur eine Nebenlinie. Es wirkt nur gegenüber Websites, die der Nutzer selbst aufruft ("Dienste der Informationsgesellschaft"). People-Search- und Adressbroker beziehen ihre Daten aber meist aus Drittquellen. Ein Löschdienst bleibt deshalb auf individuelle Anträge nach Art. 15/17/21 angewiesen.
- Das LG-Berlin-Urteil ist ein Argument, aber kein gesicherter Präzedenzfall: erste Instanz, UWG-Kontext, nicht rechtskräftig.
- Ein Open-Source-Dienst könnte GPC/ADPC trotzdem in einer Browsererweiterung mitliefern. Das hätte geringe Kosten und Signalwirkung, aber ungewisse Rechtswirkung.

### Gaps
- Ob das Berufungsverfahren (KG Berlin) gegen LG Berlin 16 O 420/19 entschieden oder anderweitig beendet wurde, war nicht auffindbar.
- Ich habe keine offizielle Stellungnahme von EDPB oder DSK zu GPC bzw. DNT als Art.-21(5)-Widerspruch gefunden. Nicht gezielt geprüft wurden EDPB-Guidelines und die DSK-Orientierungshilfe Telemedien.

## 2. § 26 TDDDG und die Einwilligungsverwaltungsverordnung (EinwV)

### Takeaway
Die EinwV gilt seit dem 01.04.2025. Die BfDI erkennt unabhängige "Dienste zur Einwilligungsverwaltung" (PIMS) an, und zwar nur für Einwilligungen nach § 25 TDDDG (Cookies, Endgerätezugriff). Websites müssen solche Dienste nicht einbinden. Laut Sekundärquelle (Stand 04.09.2026) ist genau ein Dienst anerkannt: "Consenter". Für Datenbroker, die nicht auf einer Einwilligung des Betroffenen beruhen, ist das Instrument praktisch bedeutungslos.

### Cited Findings
- Nach § 26 TDDDG wird anerkannt, wer vier Voraussetzungen erfüllt: (1) nutzerfreundliche und wettbewerbskonforme Verfahren; (2) kein wirtschaftliches Eigeninteresse an der Einwilligung oder den verwalteten Daten und Unabhängigkeit von interessierten Unternehmen; (3) Zweckbindung auf die Einwilligungsverwaltung; (4) ein Sicherheitskonzept. — [§ 26 TDDDG, gesetze-im-internet.de](https://www.gesetze-im-internet.de/ttdsg/__26.html); zusammengefasst bei [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- Die EinwV datiert vom 06.02.2025 (BGBl. 2025 I Nr. 32) und gilt seit dem 01.04.2025. Zuständig für die Anerkennung ist die BfDI (§ 8 EinwV); sie unterrichtet die Länderaufsichten (§ 9). — [EinwV](https://www.gesetze-im-internet.de/einwv/BJNR0200B0025.html); [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- Weitere Regeln der EinwV:
  - § 4 Abs. 2: Eine erneute Aufforderung zur Überprüfung der Einstellungen ist frühestens nach einem Jahr zulässig.
  - § 5: Nutzer können kostenlos zu einem anderen anerkannten Dienst wechseln und ihre Einstellungen maschinenlesbar mitnehmen.
  - § 13: Die BfDI führt ein öffentliches Register.
  - § 16: Die Anerkennung ist zu widerrufen, wenn die Voraussetzungen wegfallen.
  — [EinwV](https://www.gesetze-im-internet.de/einwv/BJNR0200B0025.html); [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- Pflichten der Websites:
  - Die Einbindung eines anerkannten Dienstes ist freiwillig (§ 18 Abs. 1 EinwV).
  - Wer einbindet, muss die Einstellungen der Endnutzer berücksichtigen (§ 19 Abs. 1).
  - Der Anbieter bleibt für die Wirksamkeit der Einwilligung nach DSGVO verantwortlich (§ 1 Abs. 2).
  — [§ 18 EinwV](https://www.gesetze-im-internet.de/einwv/__18.html); [nexvyra.de](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg)
- Laut Register (Stand 04.09.2026, Sekundärquelle) gibt es einen anerkannten Dienst: "Consenter" der Law & Innovation Technology GmbH, anerkannt am 17.10.2025. — [nexvyra.de unter Verweis auf das BfDI-Register](https://nexvyra.de/fakten/cookie-einwilligung-25-tddsg). Eine undatierte IHK-Seite sagt dagegen, es sei noch kein Dienst gelistet; sie ist vermutlich älter. — [IHK Gera](https://www.ihk.de/gera/recht-und-steuern/aktuelles-rechtundsteuern/cookie-banner-6520800). Ein BfDI-Tätigkeitsbericht trägt die Überschrift "Erster Dienst zur Einwilligungsverwaltung anerkannt". — [LfD Niedersachsen Download](https://lfd.niedersachsen.de/download/213724) [nur Snippet]
- netzpolitik.org kritisiert das Instrument unter dem Titel "Cookie-Manager: Ohne Pflicht zum Scheitern verurteilt". — [netzpolitik.org](https://netzpolitik.org/?p=502177) [nur Titel gesehen]
- Offizielle BfDI-Seite: [BfDI Einwilligungsverwaltung](https://www.bfdi.bund.de/DE/Fachthemen/Inhalte/Telefon-Internet/Einwilligungsverwaltung/Einwilligungsverwaltung.html) [nicht abgerufen]

### Inferences
- Ein gemeinnütziger Löschdienst könnte sich theoretisch selbst als § 26-Dienst anerkennen lassen, weil kein wirtschaftliches Eigeninteresse besteht. Das brächte aber nichts gegen Datenbroker: Der Anwendungsbereich beschränkt sich auf § 25 TDDDG, die Einbindung ist freiwillig, und Broker verarbeiten in der Regel auf Basis von Art. 6(1)(f), nicht auf Basis einer Einwilligung.

### Gaps
- Das BfDI-Register selbst habe ich nicht abgerufen. Ob bis November 2026 weitere Dienste anerkannt wurden, ist offen.

## 3. Robinsonlisten, Werbewiderspruch, Melderegister, Telefonbuch

### Takeaway
Robinsonlisten sind freiwillige Selbstverpflichtungen ohne Rechtsbindung. Bindend sind der direkte Widerspruch nach Art. 21(2) DSGVO gegenüber dem einzelnen Unternehmen und § 7 UWG. Beim Melderegister lassen sich Übermittlungen an Parteien und andere Empfänger per Widerspruch sperren (§ 50 Abs. 5 BMG). Der Widerspruch gegen Adressbuchverlage ist dagegen 2026 entfallen, weil § 50 Abs. 3 BMG gestrichen wurde. Die einfache Melderegisterauskunft (§ 44 BMG) kann man nicht per Widerspruch sperren, nur über eine Auskunftssperre bei Gefährdung (§ 51 BMG). Sie ist aber für Werbung und Adresshandel ausgeschlossen.

### Cited Findings
- DDV-Robinsonliste (Briefwerbung): Mitglieder verpflichten sich, eingetragene Personen nicht anzuschreiben. Die Eintragung gilt fünf Jahre. — [utopia.de](https://utopia.de/ratgeber/robinsonliste-werbestopper/); [rechtecheck.de](https://rechtecheck.de/robinsonliste/)
- Die I.D.I.-Robinsonliste (I.D.I. Verbraucherschutz e.V.) deckt auch Telefon, Mobil, Fax und E-Mail ab und ist kostenlos. Laut I.D.I. selbst sind Unternehmen in Deutschland nicht verpflichtet, Robinsonlisten zu beachten. — [rechtecheck.de](https://rechtecheck.de/robinsonliste/); [utopia.de](https://utopia.de/ratgeber/robinsonliste-so-hilft-sie-dir-bei-unerwuenschter-werbung-im-briefkasten_485422)
- Die LfDI Baden-Württemberg empfiehlt einen direkten Werbewiderspruch nach Art. 21(2) DSGVO (mit Musterschreiben). Wer ihn nicht beachtet, kann bei der Aufsicht gemeldet werden. Für Telefonwerbung ist die Bundesnetzagentur zuständig. — [LfDI BW Merkblatt 2020](https://www.baden-wuerttemberg.datenschutz.de/wp-content/uploads/2020/01/Merkblatt-LfDI-Was-Sie-gegen-unerwünschte-Werbung-tun-können-3-Aufl-Januar-2020.pdf); [Verbraucherzentrale Niedersachsen](https://www.verbraucherzentrale-niedersachsen.de/node/119836)
- § 7 UWG: Telefonwerbung gegenüber Verbrauchern braucht eine vorherige ausdrückliche Einwilligung, E-Mail-Werbung grundsätzlich eine Einwilligung (Ausnahme Bestandskunden, § 7 Abs. 3). — [§ 7 UWG](https://www.gesetze-im-internet.de/uwg_2004/__7.html) [nicht abgerufen]
- § 44 BMG (einfache Melderegisterauskunft): Herausgegeben werden nur Name, Vornamen, Doktorgrad, aktuelle Anschriften und ggf. die Tatsache des Todes. Die Auskunft setzt eine eindeutige Identifizierbarkeit voraus und die Erklärung des Anfragenden, die Daten nicht für Werbung oder Adresshandel zu verwenden (Abs. 3). Gewerbliche Nutzung muss angegeben werden (Abs. 1, 4). — [§ 44 BMG](https://www.gesetze-im-internet.de/bmg/__44.html)
- § 50 BMG: Abs. 3 (Adressbuchverlage) ist "(weggefallen)". Abs. 5 gibt ein Widerspruchsrecht gegen Übermittlungen nach Abs. 1 und 2 (Parteien und Wählergruppen vor Wahlen; Abs. 2 nach Normtext: Mandatsträger, Presse, Rundfunk für Alters- und Ehejubiläen). Im Fall des Widerspruchs wird kostenlos eine Übermittlungssperre eingerichtet. — [§ 50 BMG](https://www.gesetze-im-internet.de/bmg/__50.html)
- Laut Stadt Wiesbaden ist die Übermittlungssperre für Adressbuchverlage seit dem 09.07.2026 durch ein Bürokratierückbaugesetz entfallen. Ein Merkblatt aus Pasewalk vom Februar 2026 nennt sie noch. — [Wiesbaden](https://www.wiesbaden.de/vv/produkte/34/Uebermittlungssperren); [Pasewalk](https://www.pasewalk.de/wp-content/uploads/2026/02/Erlaeuterungen-zu-den-Uebermittlungssperren.pdf)
- § 42 Abs. 3 BMG: Familienangehörige von Mitgliedern öffentlich-rechtlicher Religionsgesellschaften, die selbst nicht Mitglied sind, können eine Übermittlungssperre beantragen (nicht für Kirchensteuerzwecke). — [§ 42 BMG](https://www.gesetze-im-internet.de/bmg/__42.html); [Kaiserslautern Hinweise](https://www.kaiserslautern.de/mb/themen/serviceportal/formulare/buergercenter/hinweise_auskunfts_uebermittlungssperre_neu.pdf)
- § 51 BMG Auskunftssperre: Sie setzt Tatsachen voraus, die eine Gefahr für Leben, Gesundheit, persönliche Freiheit oder ähnliche schutzwürdige Interessen begründen. Sie ist auf zwei Jahre befristet und verlängerbar. — [Kaiserslautern Hinweise](https://www.kaiserslautern.de/mb/themen/serviceportal/formulare/buergercenter/hinweise_auskunfts_uebermittlungssperre_neu.pdf) (die dortige Normangabe "§ 50 Abs. 4" ist vermutlich ein Fehler, gemeint § 51 Abs. 4)
- § 36 Abs. 2 BMG (Widerspruch gegen Übermittlung an das Bundesamt für Personalmanagement der Bundeswehr) und § 42 BMG sind weitere Sperrgründe, aber für Datenbroker irrelevant. — [gesetze-im-internet.de BMG](https://www.gesetze-im-internet.de/bmg/) [nicht abgerufen]
- § 17 TDDDG regelt Einträge in Endnutzerverzeichnisse (Telefonbuch, Das Örtliche): Eintrag nur auf Antrag des Teilnehmers; Mitnutzer nur mit deren Zustimmung; unentgeltlich. Der Eintrag ist damit opt-in, und ein Löschantrag beim Anbieter beendet ihn. — [§ 17 TDDDG](https://www.gesetze-im-internet.de/ttdsg/__17.html); [lxgesetze](https://lxgesetze.de/tdddg/17)
- Werbewiderspruch über die Deutsche Post (Postwurfsendungen/"Einwurf Information"): Ich habe dazu keine Quelle abgerufen.

### Inferences
- Für einen Löschdienst lohnt es sich, Quellen vorsorglich abzuschneiden: Auskunftssperre bei Gefährdung, Widerspruch nach § 50 Abs. 5 BMG, kein Telefonbucheintrag. Das ist nützlich, ersetzt aber keine Löschung bei Brokern. Seit dem Wegfall von § 50 Abs. 3 übermitteln die Melderegister ohnehin nicht mehr an Adressbuchverlage.
- Weil Robinsonlisten nicht bindend sind, sind sie bestenfalls ein Zusatzangebot. Ein Dienst sollte auf individuelle Art.-21(2)-Widersprüche setzen.

### Gaps
- Das genaue Änderungsgesetz zum Wegfall von § 50 Abs. 3 BMG (BGBl.-Fundstelle, Inkrafttreten 09.07.2026?) ist nicht verifiziert.
- Das aktuelle Verfahren der Deutschen Post (Werbewiderspruch, "Keine Werbung"-Aufkleber, Rechtsprechung) wurde nicht recherchiert.

## 4. Data Governance Act (VO 2022/868) und Daten-Governance-Gesetz (DGG)

### Takeaway
Das DGG ist 2026 in Kraft getreten (ausgefertigt am 12.05.2026, BGBl. 2026 I Nr. 141). Zuständig für Datenvermittlungsdienste ist die Bundesnetzagentur. Sie vergab im November 2026 erstmals das EU-Label für einen Datenvermittlungsdienst. Datenvermittlungsdienste, darunter solche, die Betroffenen bei der Ausübung ihrer Rechte helfen (Art. 10(b) DGA), und Datengenossenschaften (Art. 2(15)) sind anmeldepflichtig. Sie unterliegen Neutralitätspflichten, regeln aber nicht, ob eine Vertretung bei Betroffenenrechten erlaubt ist. Dafür bleiben DSGVO und RDG maßgeblich.

### Cited Findings
- Die Bundesnetzagentur übernimmt "mit Inkrafttreten des Daten-Governance-Gesetzes (DGG) heute" (Pressemitteilung vom 19.05.2026) die Aufsicht über Datenvermittlungsdienste und datenaltruistische Organisationen. — [BNetzA PM 19.05.2026](https://bundesnetzagentur.de/SharedDocs/Pressemitteilungen/DE/2026/20260519_DGA.html)
- Das DGG ist am 12.05.2026 ausgefertigt (BGBl. 2026 I Nr. 141). Eine BNetzA-Seite spricht vom "DGG vom 19. Mai 2026"; die Datumsangaben weichen also ab. — [gesetze-im-internet.de DGG](https://www.gesetze-im-internet.de/dgg/BJNR08D0A0026.html); [BNetzA DGA](https://www.bundesnetzagentur.de/dga)
- Die BNetzA nimmt Anmeldungen von Datenvermittlungsdiensten entgegen, meldet sie der Kommission und prüft die Anforderungen nach Kapitel III DGA. — [BNetzA Datenvermittlung](https://bundesnetzagentur.de/DE/Fachthemen/Digitales/Daten/DGA/Datenvermittlung/start.html)
- Im November 2026 vergab die BNetzA das erste Label "in der Union anerkannter Datenvermittlungsdienst", an ein Unternehmen aus Düsseldorf. — [BNetzA PM 16.11.2026](https://www.bundesnetzagentur.de/SharedDocs/Pressemitteilungen/DE/2026/20261116_DataAct.html) [nur Snippet]
- Gesetzgebung: Der Regierungsentwurf ging im Dezember 2025 als besonders eilbedürftig an den Bundesrat, weil die Durchführungsfrist abgelaufen war. — [BR-Drs. 767/25](https://dserver.bundestag.de/brd/2025/0767-25.pdf); [hib 20/2026](https://www.bundestag.de/presse/hib/kurzmeldungen-1136352)
- DGA-Normtext [nicht abgerufen]:
  - Art. 2(15) definiert "Datengenossenschaften" als Datenvermittlungsdienste, die von einer Organisationsstruktur aus betroffenen Personen, Einzelunternehmen oder KMU angeboten werden und ihre Mitglieder u. a. bei der Ausübung ihrer Rechte nach der DSGVO unterstützen.
  - Art. 10(b) erfasst Dienste, die Betroffene mit Datennutzern zusammenbringen, auch "zur Ausübung der Rechte der betroffenen Personen nach der VO (EU) 2016/679".
  - Art. 12 verlangt eine strukturelle Trennung, verbietet die Nutzung der Daten für eigene Zwecke und begründet eine Treuepflicht gegenüber den Betroffenen (Art. 12(m)).
  — [EUR-Lex VO 2022/868](https://eur-lex.europa.eu/eli/reg/2022/868/oj)

### Inferences
- Der DGA zielt auf Datenteilung, nicht auf Löschung. Ein Löschdienst, der nur Betroffenenanträge an Broker schickt und keine Daten an Datennutzer vermittelt, fällt wahrscheinlich nicht unter Art. 10. Ob die Anmeldepflicht greift, hängt von der Ausgestaltung ab; das ist ungeprüft. Eine Genossenschaft nach Art. 2(15) wäre eine mögliche Organisationsform mit Neutralitäts- und Treuepflichten, gibt aber keine Rechtsdienstleistungsbefugnis.

### Gaps
- Es gibt keine Quelle dazu, ob die BNetzA Löschdienste oder Betroffenenrechte-Dienste als Datenvermittlungsdienste einordnet. Der Name des ersten Labelträgers ist nicht verifiziert.

## 5. EU Data Act (VO 2023/2854)

### Takeaway
Der Data Act gilt seit dem 12.09.2025. Er betrifft vor allem Daten vernetzter Produkte und verbundener Dienste (IoT), Cloud-Wechsel und B2G-Zugang. Für Datenbroker-Löschungen ist er nach meiner Einschätzung kaum relevant.

### Cited Findings
- Die Anwendbarkeit ab 12.09.2025 sowie die Schwerpunkte (Kapitel II Zugang zu Produktdaten, Kapitel VI Cloud-Wechsel) ergeben sich aus dem Normtext; der Data Act lässt die DSGVO unberührt (Art. 1(5)). — [EUR-Lex VO 2023/2854](https://eur-lex.europa.eu/eli/reg/2023/2854/oj) [nicht abgerufen]
- Das Digital Omnibus soll DGA-Teile in den Data Act überführen. — [continentalbrief.org](https://continentalbrief.org/digital-omnibus-gdpr-cookies-data-act-explained) [nur Titel gesehen]

### Inferences
- Für einen Löschdienst ist der Data Act irrelevant. Allenfalls wäre ein Zugangsanspruch auf eigene Gerätedaten denkbar; das ist kein Broker-Szenario.

### Gaps
- In dieser Sitzung nicht primär geprüft.

## 6. Digital Omnibus (Kommissionsvorschlag Nov. 2025): Stand November 2026

### Takeaway
Das Omnibus ist ein Vorschlag und kein geltendes Recht. Der Rat hat am 21.10.2026 sein Mandat beschlossen. Das Parlament (ITRE/LIBE) hat noch keine Position, ein Ausschussvotum wird etwa für Frühjahr bzw. Ostern 2027 erwartet. Trilog-Verhandlungen haben nicht begonnen. Der vorgeschlagene Art. 88b DSGVO über maschinenlesbare Signale wurde vom Rat (Juni 2026) aus seiner Position gestrichen; sein Schicksal entscheidet der Trilog.

### Cited Findings
- Art. 88b (Kommissionsvorschlag): Verantwortliche müssen über ihre Online-Schnittstellen ermöglichen, dass Betroffene Einwilligungen automatisiert und maschinenlesbar erteilen, ablehnen und widersprechen können. Browser-Anbieter (keine KMU) müssen die technischen Mittel bereitstellen (Art. 88b(6)). Mediendiensteanbieter im Sinne des EMFA sind ausgenommen. Die Pflichten gelten 24 Monate nach Inkrafttreten. — [Osborne Clarke](https://osborneclarke.com/insights/digital-omnibus-reshapes-eu-cookie-rules-leaves-banner-fatigue-largely-intact); [iubenda](https://www.iubenda.com/en/blog/browser-level-consent-signals-digital-omnibus/)
- In einem Positionspapier (Bertelsmann, Lobbyregister) heißt die Norm "Art. 8a DSGVO (vormals Art. 88b)". Die Nummerierung hat sich in späteren Entwürfen also möglicherweise geändert. — [Lobbyregister Stellungnahme](https://www.lobbyregister.bundestag.de/media/ae/82/773739/Stellungnahme-Gutachten-SG2606090011.pdf)
- Der Rat hat Art. 88b im Juni 2026 nach Lobbying von Medien- und Werbebranche aus seinem Positionspapier entfernt. Browserhersteller und eine zivilgesellschaftliche Koalition fordern, die Norm zu behalten. — [IAPP](https://iapp.org/news/a/can-we-solve-the-cookie-banner-problem-in-the-eu-)
- Der AStV hat am 21.10.2026 das Verhandlungsmandat beschlossen (Dok. ST 14756/26). Im Parlament liegen über 1.750 Änderungsanträge zum Berichtsentwurf vom Juni 2026 vor; das Ausschussvotum wird um Ostern bzw. im Frühjahr 2027 erwartet. Die Änderungen werden frühestens 2028 wirksam. Bis dahin gelten DSGVO, ePrivacy-RL und § 25 TDDDG unverändert. — [Obligara 23.11.2026](https://obligara.com/news/2026-11-23-digital-omnibus-gdpr-one-year); [dpoas.co.il](https://dpoas.co.il/blog/digital-omnibus-council-mandate-gdpr/); [Captain Compliance](https://captaincompliance.com/education/digital-omnibus-one-year-on-gdpr-reform-status-2027/) (alles Sekundärquellen)
- Zum Ratsmandat werden u. a. eine Meldefrist für Datenpannen von 96 Stunden und weniger Cookie-Banner genannt; die Quellen weichen in Details voneinander ab. — [dpoas.co.il](https://dpoas.co.il/blog/digital-omnibus-council-mandate-gdpr/); [trueprivacy.io](https://trueprivacy.io/blog/gdpr-digital-omnibus-council-mandate)

### Inferences
- Würde Art. 88b/8a in der Kommissionsfassung Gesetz, bekäme ein automatisiertes Widerspruchssignal eine klare Rechtsgrundlage. Das betrifft aber wieder nur Online-Schnittstellen, die der Nutzer selbst besucht, nicht Broker-Datenbestände. Frühestens ab 2028 + 24 Monate relevant.
- Der Kommissionsvorschlag enthält auch Änderungen an Art. 12(5) DSGVO: Verantwortliche sollen missbräuchliche Auskunftsanträge leichter ablehnen können. Für automatisierte Massenanträge eines Löschdienstes wäre das ein Risiko. [In dieser Sitzung nicht quellengeprüft; siehe Gaps.]

### Gaps
- Den genauen Wortlaut der vorgeschlagenen Änderung von Art. 12(5) DSGVO (Missbrauch, Auskunftsrecht zu "anderen Zwecken als Datenschutz") und die Ratsfassung dazu habe ich nicht abgerufen. Primärquelle wäre COM(2025) 837 auf [digital-strategy.ec.europa.eu](https://digital-strategy.ec.europa.eu).
- Keine offizielle EU-Quelle (Rat/Parlament) abgerufen; der Stand beruht auf Kanzlei- und Fachblogs.

## 7. Bestehende Modelle: Datenanfragen.de, My Data Done Right, noyb, kommerzielle Dienste, Verbraucherzentralen

### Takeaway
Datenanfragen.de e.V. ist ein gemeinnütziger Verein mit Open-Source-Generator und moderierter Unternehmensdatenbank. Die Anfragen verschickt der Nutzer selbst; dadurch bleibt der Verein außerhalb einer Vertretung. Kommerzielle Dienste wie Incogni berufen sich auf DSGVO/CCPA und treten für Kunden auf; die genaue Vollmachtskonstruktion nach EU-Recht ist öffentlich kaum dokumentiert. Eine Vertretung durch Organisationen sieht die DSGVO nur in Art. 80 vor, und zwar für Beschwerden und Klagen, nicht für Betroffenenanträge.

### Cited Findings
- Datenanfragen.de e.V. ist ein gemeinnütziger Verein und betreibt die Website und ihre Übersetzungen. Der Generator erzeugt Anfragen, mit denen Nutzer Unternehmen kontaktieren. Der Verein moderiert eine Datenbank von Unternehmen im EWR mit Datenschutzkontakten und Angaben zum Anfrageprozess. Er finanziert sich über Spenden und Mitgliedsbeiträge und ist Mitglied der Initiative Transparente Zivilgesellschaft. Den Code veröffentlicht er auf GitHub. Zum RDG äußert sich die Vereinsseite nicht. — [datenanfragen.de/verein](https://www.datenanfragen.de/verein/)
- RDG-Rahmen: Das RDG regelt die Befugnis zu außergerichtlichen Rechtsdienstleistungen; die Aufsicht liegt beim Bundesamt für Justiz. Legal-Tech-Angebote können erfasst sein. — [RDG](https://www.gesetze-im-internet.de/rdg/); [WD 7-111/19 Bundestag](https://www.bundestag.de/resource/blob/654316/ad2c5f4740d04d817ba6f7b6f18074cf/WD-7-111-19-pdf-data.pdf); [vzbv-Gutachten Legal Tech 2023](https://www.vzbv.de/sites/default/files/2024-02/23-12-02_vzbv_Gutachten_Legal-Tech.pdf)
- Ergänzende Normen [nicht abgerufen]: § 6 RDG erlaubt unentgeltliche Rechtsdienstleistungen außerhalb familiärer Beziehungen nur unter Anleitung einer juristisch qualifizierten Person. § 7 RDG erlaubt Vereinigungen Rechtsdienstleistungen für ihre Mitglieder im Rahmen ihres satzungsmäßigen Aufgabenbereichs, ebenfalls unter Anleitung. — [RDG](https://www.gesetze-im-internet.de/rdg/)
- Incogni (gehört zu Surfshark) beruft sich gegenüber Brokern auf DSGVO, CCPA und UK-GDPR. Laut eigener Angabe stehen die Server in Deutschland. — [Incogni About](https://incogni.com/about-us). Incogni reichte 2023 bei der niederländischen Datenschutzbehörde Beschwerde gegen die GfK ein, weil diese Löschanträge seiner Kunden ignoriert habe. — [vpnoverview](https://vpnoverview.com/news/incogni-claims-gfk-group-is-ignoring-right-to-erasure-requests/); [adnkronos](https://www.adnkronos.com/incogni-takes-legal-action-against-gfk-group-for-ignoring-customers-right-to-be-forgotten-under-gdpr_3lu7fT4LUYfGijtveANFFC)
- Consumer Reports (US) stellt fest, dass Empfänger mit Anträgen von Agenten wie Incogni und Optery Probleme haben und dass Agenten einen leichteren Nachweis ihrer Bevollmächtigung brauchen. — [Consumer Reports](https://www.consumerreports.org/privacy/authorized-agents-plan-to-make-it-easier-to-delete-your-data-a8655835448)
- ADPC und Beschwerden: noyb nutzt Art. 80 DSGVO für Verbandsbeschwerden und -klagen. — [noyb](https://noyb.eu/node/282); [EUR-Lex DSGVO Art. 80](https://eur-lex.europa.eu/eli/reg/2016/679/oj) [nicht abgerufen]

### Inferences
- Das Modell von Datenanfragen.de (Nutzer versendet selbst, der Verein liefert Vorlagen und Kontaktdaten) ist der bewährte Weg für ein Open-Source-Projekt, um RDG-Risiken und die Haftung als Bevollmächtigter zu vermeiden. Es ist aber weniger automatisiert als Incogni.
- Ein Hybrid wäre ein lokales Tool (Client), das Anträge im Namen des Nutzers aus dessen eigenem Postfach versendet. Rechtlich bleibt der Nutzer Absender, technisch ist der Ablauf automatisiert.

### Gaps
- Nicht recherchiert wurden My Data Done Right (Bits of Freedom), Mydatarequest, Mine, die EU-Vollmachtsmodelle von Optery und DeleteMe sowie die Musterbriefe der Verbraucherzentralen.
- Ob es Rechtsprechung zur Wirksamkeit von Vollmachten bei DSGVO-Anträgen gibt (Identitätsprüfung, Art. 12(6)), habe ich nicht geprüft.

## 8. USA-Vergleich: California Delete Act / DROP, Authorized Agents; EU-Pendant

### Takeaway
Kalifornien betreibt seit dem 01.01.2026 eine zentrale staatliche Löschplattform (DROP). Registrierte Datenbroker müssen sie seit dem 01.08.2026 mindestens alle 45 Tage abrufen und die Anträge abarbeiten; im August 2026 gab es die erste Durchsetzungsmaßnahme. Ein vergleichbares zentrales Löschregister gibt es in der EU und in Deutschland nicht, und ich habe keinen konkreten Vorschlag dafür gefunden. Es fehlt bereits eine Registrierungspflicht für Datenbroker.

### Cited Findings
- Seit dem 01.01.2026 können Kalifornier über DROP mit einem einzigen Antrag die Löschung bei allen registrierten Datenbrokern verlangen. — [CalPrivacy DROP](https://privacy.ca.gov/drop/); [CDT 01/2026](https://cdt.ca.gov/newsroom/2026/01/california-gives-residents-new-control-over-who-profits-from-their-personal-data/)
- Broker müssen DROP-Anträge ab dem 01.08.2026 mindestens alle 45 Tage verarbeiten. Die Verbraucherseite nennt eine Löschfrist von 90 Tagen. — [CalPrivacy How DROP works](https://privacy.ca.gov/drop/how-drop-works); [CalPrivacy Blog 07/2026](https://privacy.ca.gov/2026/07/drop-data-broker-deletions-how-do-they-work/); [Malwarebytes 08/2026](https://www.malwarebytes.com/blog/news/2026/08/californians-can-tell-data-brokers-to-drop-their-information)
- Bis Juni 2026 hatten sich über 300.000 Kalifornier angemeldet, die Zahl registrierter Broker erreichte einen Rekord (über 500 bzw. über 600, je nach Seite). — [CalPrivacy 06/2026](https://privacy.ca.gov/2026/06/privacy-momentum-builds-300000-californians-sign-up-for-drop-as-registered-data-brokers-hit-a-record-high/); [CalPrivacy Data brokers](https://privacy.ca.gov/data-brokers)
- Die erste Durchsetzungsmaßnahme nach dem Data-Broker-Gesetz richtete sich gegen LocateSmarter (Mitteilung vom 13.08.2026). — [gov.ca.gov 13.08.2026](https://www.gov.ca.gov/2026/08/13/icymi-california-takes-historic-action-against-data-brokers/)
- CCPA "authorized agents": Seit 2020 dürfen Verbraucher Agenten beauftragen. Nach Consumer Reports wollen die Agenten einen leichteren Vollmachtsnachweis. — [Consumer Reports](https://www.consumerreports.org/privacy/authorized-agents-plan-to-make-it-easier-to-delete-your-data-a8655835448)
- Andere Bundesstaaten, etwa Vermont mit H.211 (2026), prüfen DROP-ähnliche Modelle; CalPrivacy hat dazu ausgesagt. — [Vermont Legislature Testimony 06.05.2026](https://legislature.vermont.gov/Documents/2026/Workgroups/Senate%20Economic%20Development/Bills/H.211/Witness%20Testimony/H.211~Maureen%20Mahoney~CalPrivacy%20Testimony%20~5-6-2026.pdf)

### Inferences
- Ein EU- oder deutsches "zentrales Löschregister" bräuchte erst eine Registrierungspflicht für Datenbroker, die es in DSGVO und deutschem Recht nicht gibt, und einen gesetzlichen Abrufzwang. Ohne Gesetz könnte ein Open-Source- oder Vereinsprojekt nur eine freiwillige Broker-Datenbank führen, wie es Datenanfragen.de bereits tut.

### Gaps
- Ich habe keine EU- oder deutschen Vorschläge für ein zentrales Datenbroker-Register oder eine Löschplattform gefunden; gezielt gesucht habe ich dazu nicht, und vzbv-/Bundestagsanträge sind nicht geprüft.
