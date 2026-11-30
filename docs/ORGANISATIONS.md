# 404ME in organisations

404ME is free for everyone to use (MIT OR Apache-2.0). This page summarises what organisations should consider when they run 404ME **for other people** – for example associations, advice centres, or employers offering it as a benefit. It is not legal advice. The legal references are to EU and German law.

## What is built in

- Multiple profiles per installation.
- Representation: enter an authorised person or organisation in the profile. Letters then read "on behalf of and with a mandate from …", and replies go to the representative.
- `404me mandate <broker> --valid-until YYYY-MM-DD` creates a **mandate per broker** (modelled on the CNIL recommendation: rights, purpose, duration, recipient of the reply; no damages claims).

## What you need to clarify yourself

| Topic | In short | Source |
|---|---|---|
| Role under the GDPR | Whoever manages other people's profiles is a controller in their own right: legal basis, information, security, possibly a data protection impact assessment | Art. 4(7), 13, 32, 35 GDPR |
| Legal services (Germany) | Standard letters without individual assessment are unproblematic (Federal Court of Justice, *Smartlaw*). Assessing rejections or weighing exceptions is a legal service – only free of charge with legal supervision (§ 6 RDG), as an association for its members (§ 7 RDG), consumer advice centres (§ 8 RDG) or lawyers | §§ 2, 6–8 RDG |
| Mandate | Specific per broker and right; blanket mandates are sometimes not accepted. Assigning the rights does not work | §§ 164 ff. BGB; BGH VI ZR 430/24 |
| Hosted operation | 404ME is built to run locally. Running it centrally for many people needs its own security and role concept, and a check whether the Data Governance Act applies (in Germany: Bundesnetzagentur) | Art. 10 ff. DGA |
| Representative complaints | Non-profit data protection associations can represent data subjects in complaints and lawsuits | Art. 80 GDPR |

In detail (German): [recht/Rechtsrahmen.md](recht/Rechtsrahmen.md).
