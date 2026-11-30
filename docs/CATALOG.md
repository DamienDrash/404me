# Catalog guide

The catalog (`catalog/`, CC0-1.0) is the heart of 404ME. It is built into every program and can additionally be loaded as a signed update.

## Layout

```text
catalog/
  brokers/<country>/<id>.yaml  one company per file, file name = id
  authorities/authorities.yaml data protection supervisory authorities
  schema/broker.schema.json    JSON schema for editors
```

## Broker entry

```yaml
id: example-address                # kebab-case, stable, = file name
name: "Example Address GmbH"       # as stated in the imprint
jurisdiction: DE                   # seat, ISO 3166-1 alpha-2
categories: [address-broker]       # address-broker, credit-agency, lettershop, market-research,
                                   # people-search, directory, data-marketplace, adtech
eu_establishment: true
art27_representative: null         # required for non-EU companies: representative or "missing"
contacts:
  privacy_email: "privacy@…"       # exactly as published
  dpo_email: null
  postal: "Company, Data Protection, Street No, Postcode City, Country"
  web_form: null                   # https URL, if only a form is offered
source:
  url: "https://…/privacy"         # page on which the contacts are published
  retrieved: 2026-11-30
identity:
  matching_fields: [name, address] # what the broker typically knows (birthdate is only sent then)
  known_id_demand: false           # true only with evidence
search: null                       # maintainers only: {url_template, robots_ok}
behaviour:
  known_tactics: []                # e.g. [nur-formular, ausweis-forderung, keine-antwort]
notes: "One neutral sentence."
last_verified: 2026-11-30
```

The letter language follows `jurisdiction` (see `letter_language_for` in the core), unless the profile chooses one.

## Rules

1. **A source is required** – the company's own website. Do not copy addresses from third-party lists unchecked (not even from datenanfragen/data, although it is CC0 – many entries are outdated).
2. **No personal data** of employees. If only a personal mailbox is published, set `privacy_email: null` and use the postal address.
3. **Stay neutral.** `known_tactics` only with traceable experience.
4. **Search** (`search`) is only enabled by maintainers, after checking robots.txt and the terms of use (`robots_ok: true`).
5. Entries older than 12 months produce a warning and should be re-checked.

## Validate

```bash
cargo run -p four04me-cli -- catalog validate
```

CI validates every pull request.
