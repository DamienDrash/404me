# Data leaks

Data brokers are one way your data spread; data leaks (breaches) are another. 404ME
answers four questions about leaks and then helps with the next steps:

1. **Where were leaks found?** Which companies that hold your data had a leak.
2. **What leaked?** Email addresses, passwords, addresses, birth dates, card data …
3. **Where did it leak from?** The company whose systems leaked. That company is
   the controller you can write to.
4. **What now?** Steps to protect yourself, and letters to the company and, if
   needed, to your data protection authority.

The list of known leaks comes from [Have I Been Pwned](https://haveibeenpwned.com)
(HIBP), licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). 404ME shows
the attribution wherever it shows leak data.

## Finding the leaks that concern you

The leak list itself (about 1,000 leaks with company, date and what leaked) is public
and downloaded without any personal data (`404me leaks update`, or *Update list* in the
app). It is stored as `breaches.json` in the 404ME data folder.

Three ways link leaks to a person, from the most private to the least:

| Way | What it shows | What leaves your device |
|---|---|---|
| **Services you name** (domains, web or email addresses) | You had an account with a company that had a leak | Nothing |
| **Mailbox scan** of the senders in your INBOX (the mail account already set up) | The same, found automatically: companies that write to you and had a leak | Nothing new: 404ME reads only the senders (IMAP envelopes, read-only) of the newest 20,000 mails over your own IMAP connection; only matches are kept |
| **HIBP account search** with your own API key | That your **email address itself** is in a leak | Your email addresses go to HIBP |

Only the HIBP account search proves that your address was in a leak. The other two
show that you had an account with the company. A leak counts as **confirmed** when HIBP
found your address, or when you record that the company confirmed it (its answer to
your access request, or its notification under Art. 34 GDPR).

### HIBP account search

HIBP charges for searching by email address. You need your own key from
[haveibeenpwned.com/API/Key](https://haveibeenpwned.com/API/Key) (the smallest plan
cost USD 4.39 a month, billed yearly, in December 2026; 10 searches a minute). 404ME runs no server and has no key of its own, so the
key and the searches stay yours.

Before the first search 404ME asks for your consent: your email addresses are sent to
HIBP, a service run from Australia. The key is kept in your operating system's keychain
(`FOUR04ME_HIBP_KEY` replaces it on systems without a keychain). Removing the key also
removes the consent. 404ME waits between addresses and follows HIBP's `Retry-After`
when the rate limit is reached. HIBP's terms ask for a user agent; 404ME sends
`404ME/<version>`.

## What 404ME shows for a leak

- Company, date of the leak, number of affected accounts, HIBP's description (English).
- What leaked, translated into your language.
- Notes from HIBP: not verified, probably fabricated, sensitive (such as adult or
  health sites), spam list, malware or stealer log. Spam lists, malware and stealer-log
  collections and fabricated sets name no company, so 404ME offers no letter for them.
- How the leak was found (your address, a service you named, a sender in your mailbox).

## Next steps

Steps depend on what leaked. You tick them off; 404ME keeps the list per person.

| Leaked | Step |
|---|---|
| Passwords, password hints, tokens, security answers | Change the password there, change it everywhere you reused it, turn on two-factor sign-in, change security questions |
| Card or bank data, payment histories | Check statements, tell the bank or card issuer, replace the card |
| ID numbers, or birth date with name or address | Watch for identity theft; ask the credit agencies what they hold (Art. 15 GDPR) – 404ME writes these requests too |
| Email addresses | Expect phishing that uses the leak as a pretext |
| Phone numbers | Expect fake texts and calls |
| A company is named | Ask the company what happened to your data (access request) |

## Letters

A letter about a leak is an ordinary 404ME case. The company behind the leak takes the
place of a broker, so deadlines, reminders, reply matching, the dossier and complaints
work as for brokers. One open case per person and company.

Who to write to: the company's privacy contact from its privacy notice (Art. 13
GDPR requires it there). You enter name, email and/or postal address and country once
per leak; 404ME does not guess addresses. The country selects the letter's language.

1. **Access request about the leak** (`leak_access`, Art. 15 GDPR, one month). Asks for
   a copy of your data and, about the incident, what was affected (including how
   passwords were stored), what kind of incident it was and how it came about, when it
   happened and was discovered, the likely consequences and measures taken, advice on
   how to protect yourself, a contact point, and whether you were notified under
   Art. 34 or which exception the company relies on. These questions are based on
   Art. 34(2) and 33(3) GDPR and partly go beyond them; the letter asks for those parts
   as a request. It also asks to be told about later findings. Optional: erasure of data no longer
   needed, including the account (Art. 17(1)(a)); the letter asks the company to answer
   first and erase afterwards, so the information stays complete. The access request
   never mentions money (see below).
2. **Compensation claim** (`leak_damages`, Art. 82 GDPR). Optional and separate. Only
   when the leak is confirmed and the access request has been sent, and only for
   yourself. The letter states the legal basis and the case law (CJEU C-300/21,
   C-340/21; German Federal Court of Justice VI ZR 10/24), adds your own description of
   the consequences if you give one, and asks for a sum you name or for an offer. It
   asks for an answer within 14 days. 404ME never asks for bank details in letters.
3. **Complaint** to your data protection authority (Art. 77 GDPR) with the reason
   *breach*: asks the authority to examine security (Art. 32), notification (Art. 33,
   34) and the answer to your access request. Only for a confirmed leak and a sent
   access request. If the company does not answer the access request in time, the usual
   reasons (no response, rejected) apply as for brokers.

### Rules 404ME enforces

- **No money in requests.** Access requests never mention compensation. Coupling
  requests with money claims can make them abusive (CJEU C-526/24, Brillen Rottler,
  19 March 2026; see [legal framework](legal/LEGAL-FRAMEWORK.md)). The compensation
  claim is a separate letter for a leak that really happened, and 404ME never drafts it
  on its own.
- **Only true statements.** "My address is in the leak" only when HIBP found it; "my
  data were affected" (claim, complaint) only for a confirmed leak; follow-up letters
  only after the request was sent.
- **Own claims only.** A damages claim for someone else can be a legal service under
  the German Legal Services Act (RDG); profiles with a mandate cannot draft one.
- **No legal assessment.** 404ME does not judge whether a claim will succeed or what
  amount is appropriate. For that, ask a consumer advice centre or a lawyer.
- **Time limits are yours to watch.** Claims become time-barred – in Germany usually
  three years from the end of the year in which you learned of the damage (§§ 195, 199
  German Civil Code). Sending the claim letter alone does not stop that clock, and
  404ME does not track it. Keep proof that your letters arrived.

The leak letters were compared clause by clause with published model letters, the
EDPB guidelines on data breaches and the official texts of the judgments they cite;
every clause and its source is listed in [TEMPLATE-SOURCES.md](legal/TEMPLATE-SOURCES.md)
(sections 2.8–2.10), and the sources are archived in [legal/sources/](legal/sources/README.md).
Like all 404ME templates they have not been reviewed by a lawyer yet
([issue #7](https://github.com/DamienDrash/404me/issues/7)).

## Where the data are

- Leaks per person, steps, and the company contacts: in the encrypted database
  (SQLCipher), deleted with the person.
- The public leak list: `breaches.json` in the data folder (owner-only permissions).
- The HIBP key: in the operating system's keychain.
- Mailbox scan: sender domains are held in memory only; matches are stored as leaks.

## Command line

```bash
404me leaks update                          # download the public leak list
404me leaks search adobe                    # look a leak up
404me leaks check --domain adobe.com        # services you name (on the device)
404me leaks check --mailbox                 # senders in your mailbox
404me leaks hibp-key                        # your own HIBP key, with consent
404me leaks check --hibp                    # your addresses at HIBP
404me leaks list                            # your leaks
404me leaks show <leak>                     # details, steps, letters
404me leaks step <leak> change-password     # tick a step off
404me leaks controller <leak> --name "…" --email privacy@…   # whom to write to
404me leaks request <leak> --erase          # access request (+ erasure)
404me leaks confirm <leak>                  # the company confirmed it
404me leaks damages <leak> --amount 500 --impact "…"         # compensation claim
404me complain <ref> --reason breach        # complaint about the leak
```

## AI assistant (MCP)

The MCP server stays offline: it matches against the downloaded list but does not
download it, does not search HIBP and does not scan the mailbox. Reading tools:
`list_leaks`, `get_leak`, `search_breaches`. Writing tools: `check_leaks_by_domain`,
`draft_leak_request`, `draft_leak_damages`, `update_leak`; `draft_complaint` accepts the
reason `breach`. See [MCP.md](MCP.md).
