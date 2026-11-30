# Katalog-Leitfaden

Der Katalog (`catalog/`, CC0-1.0) ist das Herz von 404ME. Er wird in jedes Programm eingebaut und kann zusätzlich als signiertes Update geladen werden.

## Aufbau

```text
catalog/
  brokers/<land>/<id>.yaml     ein Unternehmen pro Datei, Dateiname = id
  authorities/authorities.yaml Datenschutzaufsichtsbehörden
  schema/broker.schema.json    JSON-Schema für Editoren
```

## Broker-Eintrag

```yaml
id: beispiel-adress                # kebab-case, stabil, = Dateiname
name: "Beispiel Adress GmbH"       # laut Impressum
jurisdiction: DE                   # Sitz, ISO 3166-1 alpha-2
categories: [address-broker]       # address-broker, credit-agency, lettershop, market-research,
                                   # people-search, directory, data-marketplace, adtech
eu_establishment: true
art27_representative: null         # Pflicht bei Nicht-EU-Firmen: Vertreter oder "missing"
contacts:
  privacy_email: "datenschutz@…"   # genau wie veröffentlicht
  dpo_email: null
  postal: "Firma, Abteilung Datenschutz, Straße Nr, PLZ Ort, Land"
  web_form: null                   # https-URL, falls nur Formular
source:
  url: "https://…/datenschutz"     # Seite, auf der die Kontakte stehen
  retrieved: 2026-11-30
identity:
  matching_fields: [name, address] # was der Broker typischerweise kennt (birthdate wird nur dann gesendet)
  known_id_demand: false           # true nur mit Beleg
search: null                       # nur Maintainer: {url_template, robots_ok}
behaviour:
  known_tactics: []                # z. B. [nur-formular, ausweis-forderung, keine-antwort]
notes: "Ein neutraler Satz."
last_verified: 2026-11-30
```

## Regeln

1. **Quelle ist Pflicht** – die eigene Website des Unternehmens. Keine Adressen aus Drittlisten ungeprüft übernehmen (auch nicht aus datenanfragen/data, obwohl CC0 – viele Einträge sind veraltet).
2. **Keine Personendaten** von Mitarbeitenden. Ist nur ein persönliches Postfach veröffentlicht, `privacy_email: null` und Postanschrift nutzen.
3. **Neutral formulieren.** `known_tactics` nur mit nachvollziehbarer Erfahrung.
4. **Suche** (`search`) wird nur von Maintainern freigegeben, nach Prüfung von robots.txt und Nutzungsbedingungen (`robots_ok: true`).
5. Einträge, die älter als 12 Monate sind, erzeugen eine Warnung und sollten neu geprüft werden.

## Prüfen

```bash
cargo run -p four04me-cli -- catalog validate
```

Die CI prüft jeden Pull Request.
