//! Domain model: profiles, requests, status machine and deadlines.

use chrono::{DateTime, Datelike, Days, Local, Months, NaiveDate, Utc, Weekday};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Msg, Result};

/// A person whose data should be removed. Organisations and families can keep several.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub full_name: String,
    /// Current postal address, one line ("Straße 1, 12345 Ort").
    pub address: String,
    #[serde(default)]
    pub previous_addresses: Vec<String>,
    #[serde(default)]
    pub emails: Vec<String>,
    #[serde(default)]
    pub phones: Vec<String>,
    /// ISO date; only sent to brokers that list `birthdate` in their matching fields.
    #[serde(default)]
    pub birthdate: Option<String>,
    /// ISO 3166-1 alpha-2, e.g. "DE".
    pub country: String,
    /// ISO 3166-2 subdivision suffix, e.g. "NW". Selects the supervisory authority.
    #[serde(default)]
    pub region: Option<String>,
    /// Language of the interface for this person: one of [`crate::i18n::LANGUAGES`].
    #[serde(default = "default_lang")]
    pub language: String,
    /// Language of letters. `None` = the language of the recipient's country
    /// (see [`crate::i18n::letter_language_for`]).
    #[serde(default)]
    pub letter_language: Option<String>,
    /// Set when someone else acts for this person with a written mandate.
    #[serde(default)]
    pub agent: Option<Agent>,
}

fn default_lang() -> String {
    "de".into()
}

/// The person or organisation acting on behalf of a profile (Vertretung mit Vollmacht).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Agent {
    pub name: String,
    pub address: String,
    pub email: String,
}

impl Profile {
    pub fn validate(&self) -> Result<()> {
        if self.full_name.trim().len() < 3 {
            return Err(Error::Invalid(Msg::code("fullNameRequired", "full name is required")));
        }
        if self.address.trim().len() < 5 {
            return Err(Error::Invalid(Msg::code(
                "addressRequired",
                "postal address is required",
            )));
        }
        if self.country.len() != 2 {
            return Err(Error::Invalid(Msg::code(
                "countryCode",
                "country must be a 2-letter code",
            )));
        }
        let langs = crate::i18n::LANGUAGES.join(", ");
        if !crate::i18n::is_supported(&self.language) {
            return Err(Error::Invalid(Msg::code(
                "language",
                format!("language must be one of {langs}"),
            )));
        }
        if let Some(l) = &self.letter_language
            && !crate::i18n::is_supported(l)
        {
            return Err(Error::Invalid(Msg::code(
                "language",
                format!("letter language must be one of {langs}"),
            )));
        }
        Ok(())
    }

    /// Language of letters to a recipient based in `country`.
    pub fn letter_language_for(&self, country: &str) -> String {
        self.letter_language
            .clone()
            .unwrap_or_else(|| crate::i18n::letter_language_for(country).to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestKind {
    /// Art. 21 + 17 + 19 (+ optional 15) bundle — the main request.
    Bundle,
    /// Art. 15 only.
    Access,
    Reminder,
    IdentityReply,
    Complaint,
    Mandate,
    /// After a data leak: Art. 15 access to what the leak affected (+ optional Art. 17).
    LeakAccess,
    /// After a confirmed data leak: claim for compensation under Art. 82 GDPR.
    LeakDamages,
}

impl RequestKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bundle => "bundle",
            Self::Access => "access",
            Self::Reminder => "reminder",
            Self::IdentityReply => "identity_reply",
            Self::Complaint => "complaint",
            Self::Mandate => "mandate",
            Self::LeakAccess => "leak_access",
            Self::LeakDamages => "leak_damages",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "bundle" => Self::Bundle,
            "access" => Self::Access,
            "reminder" => Self::Reminder,
            "identity_reply" => Self::IdentityReply,
            "complaint" => Self::Complaint,
            "mandate" => Self::Mandate,
            "leak_access" => Self::LeakAccess,
            "leak_damages" => Self::LeakDamages,
            o => return Err(Error::Invalid(format!("unknown request kind {o}").into())),
        })
    }
    /// Main requests start a case with its own deadline.
    pub fn is_primary(self) -> bool {
        matches!(self, Self::Bundle | Self::Access | Self::LeakAccess)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// Sent through the user's SMTP account.
    Smtp,
    /// Written as .eml draft for the user to send.
    Draft,
    /// Printed letter.
    Letter,
    /// Submitted by the user in a web form.
    WebForm,
    /// To be filed by the user (complaint portal).
    Portal,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Smtp => "smtp",
            Self::Draft => "draft",
            Self::Letter => "letter",
            Self::WebForm => "web_form",
            Self::Portal => "portal",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "smtp" => Self::Smtp,
            "draft" => Self::Draft,
            "letter" => Self::Letter,
            "web_form" => Self::WebForm,
            "portal" => Self::Portal,
            o => return Err(Error::Invalid(format!("unknown channel {o}").into())),
        })
    }
}

/// Status of a case (stored on the primary request).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Sent,
    /// Broker asked a question (usually identity).
    Query,
    Completed,
    Rejected,
    Overdue,
    Reminded,
    ComplaintDrafted,
    ComplaintFiled,
    /// Handed over to the user / consumer centre / lawyer (no automated legal assessment).
    Escalated,
    /// Data appeared again after completion; a new request is allowed.
    Refound,
}

impl Status {
    pub const ALL: [Status; 11] = [
        Self::Draft,
        Self::Sent,
        Self::Query,
        Self::Completed,
        Self::Rejected,
        Self::Overdue,
        Self::Reminded,
        Self::ComplaintDrafted,
        Self::ComplaintFiled,
        Self::Escalated,
        Self::Refound,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Sent => "sent",
            Self::Query => "query",
            Self::Completed => "completed",
            Self::Rejected => "rejected",
            Self::Overdue => "overdue",
            Self::Reminded => "reminded",
            Self::ComplaintDrafted => "complaint_drafted",
            Self::ComplaintFiled => "complaint_filed",
            Self::Escalated => "escalated",
            Self::Refound => "refound",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|x| x.as_str() == s)
            .ok_or_else(|| Error::Invalid(format!("unknown status {s}").into()))
    }
    /// Human-readable name in `lang`.
    pub fn label(self, lang: &str) -> String {
        crate::i18n::t(lang, &format!("status.{}", self.as_str()))
    }
    /// Next step for a case in this state, in `lang`.
    pub fn next_step(self, lang: &str) -> String {
        crate::i18n::t(lang, &format!("next.{}", self.as_str()))
    }
    /// A case in one of these states blocks a new primary request to the same broker.
    pub fn is_open(self) -> bool {
        !matches!(self, Self::Completed | Self::Refound | Self::Escalated)
    }

    /// Transitions a user (or the MCP assistant) may set by hand. A draft
    /// becomes "sent" only by sending it or recording that it was sent
    /// (`mark_sent`), never by a bare status change: otherwise the record
    /// would show a request as sent that never left (security review M1).
    pub fn can_set_manually(self, to: Status) -> bool {
        self.can_transition(to) && !(self == Status::Draft && to == Status::Sent)
    }

    /// Allowed manual/automatic transitions.
    pub fn can_transition(self, to: Status) -> bool {
        use Status::*;
        matches!(
            (self, to),
            (Draft, Sent)
                | (
                    Sent | Query | Overdue | Reminded | ComplaintDrafted | ComplaintFiled,
                    Completed
                )
                | (Sent | Query | Overdue | Reminded, Rejected)
                | (Sent | Overdue | Reminded, Query)
                | (Query, Sent)
                | (Sent | Query, Overdue)
                | (Overdue, Reminded)
                | (Reminded | Rejected | Overdue, ComplaintDrafted)
                | (
                    ComplaintDrafted | Sent | Query | Overdue | Reminded | Rejected,
                    ComplaintFiled
                )
                | (
                    Rejected | ComplaintFiled | ComplaintDrafted | Reminded | Overdue,
                    Escalated
                )
                | (Completed, Refound)
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub id: String,
    /// Human-readable reference used in subjects, e.g. `404ME-7K2Q9F`.
    pub reference: String,
    pub profile_id: String,
    pub broker_id: String,
    pub kind: RequestKind,
    pub channel: Channel,
    pub status: Status,
    pub subject: String,
    pub body: String,
    pub recipient: Option<String>,
    pub created_at: DateTime<Utc>,
    pub sent_at: Option<DateTime<Utc>>,
    pub message_id: Option<String>,
    pub deadline_at: Option<DateTime<Utc>>,
    pub extended_until: Option<DateTime<Utc>>,
    pub parent_id: Option<String>,
    pub status_changed_at: DateTime<Utc>,
}

impl Request {
    /// Last day of the current deadline (extended, if an extension is on record).
    pub fn effective_deadline(&self) -> Option<DateTime<Utc>> {
        self.extended_until.or(self.deadline_at).map(deadlines::last_day)
    }
}

/// Timing rules (Art. 12(3) GDPR plus grace periods chosen by the project).
///
/// Periods are counted in calendar days of the user's local time under Regulation (EEC,
/// Euratom) No 1182/71, as the EDPB does (Guidelines 01/2022, paras 160-161): the last day
/// belongs to the period, and a period that would end on a Saturday, Sunday or public
/// holiday ends with the next working day.
pub mod deadlines {
    use super::*;

    fn local_date(d: DateTime<Utc>) -> NaiveDate {
        d.with_timezone(&Local).date_naive()
    }

    /// Easter Sunday (Gregorian calendar, anonymous algorithm).
    fn easter(year: i32) -> Option<NaiveDate> {
        let (a, b, c) = (year % 19, year / 100, year % 100);
        let g = (8 * b + 13) / 25;
        let h = (19 * a + b - b / 4 - g + 15) % 30;
        let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
        let m = (a + 11 * h + 22 * l) / 451;
        let n = h + l - 7 * m + 114;
        NaiveDate::from_ymd_opt(year, (n / 31) as u32, (n % 31 + 1) as u32)
    }

    /// Public holidays kept in most EU countries. Purely national holidays are not
    /// covered; whose holidays count is not settled, so a later day is the careful choice.
    fn is_holiday(d: NaiveDate) -> bool {
        if matches!((d.month(), d.day()), (1, 1) | (5, 1) | (12, 25) | (12, 26)) {
            return true;
        }
        // Good Friday, Easter Monday, Ascension Day, Whit Monday.
        easter(d.year()).is_some_and(|e| matches!((d - e).num_days(), -2 | 1 | 39 | 50))
    }

    fn next_working_day(mut d: NaiveDate) -> NaiveDate {
        while matches!(d.weekday(), Weekday::Sat | Weekday::Sun) || is_holiday(d) {
            let Some(next) = d.succ_opt() else { break };
            d = next;
        }
        d
    }

    /// Last day of a period of `months` that began with the event on `from`. Stored at
    /// noon, so that the day stays the same when the computer changes its time zone.
    fn period_end(from: DateTime<Utc>, months: u32) -> DateTime<Utc> {
        local_date(from)
            .checked_add_months(Months::new(months))
            .and_then(|d| crate::i18n::local_day(next_working_day(d), 12, 0))
            .unwrap_or(from)
    }

    /// The day a deadline really ends. Only differs for deadlines stored by earlier
    /// versions or named by the broker that fall on a day of rest.
    pub fn last_day(deadline: DateTime<Utc>) -> DateTime<Utc> {
        let d = local_date(deadline);
        let end = next_working_day(d);
        if end == d {
            return deadline;
        }
        crate::i18n::local_day(end, 12, 0).unwrap_or(deadline)
    }

    /// 1.0.0-alpha.1 stored the end of an extension as 23:59 UTC, which east of Greenwich
    /// is already the next day. Reads such a value as the day that was entered.
    pub fn stored_extension(until: DateTime<Utc>) -> DateTime<Utc> {
        if until.time() != chrono::NaiveTime::from_hms_opt(23, 59, 0).unwrap_or_default() {
            return until;
        }
        crate::i18n::local_day(until.date_naive(), 23, 59).unwrap_or(until)
    }

    /// Whether a deadline has passed: only once its last day is over. Also moves
    /// deadlines stored by earlier versions, or set by the broker, off a day of rest.
    pub fn passed(deadline: DateTime<Utc>, now: DateTime<Utc>) -> bool {
        local_date(now) > next_working_day(local_date(deadline))
    }

    /// Whether `a` is a later calendar day than `b`.
    pub fn later_day(a: DateTime<Utc>, b: DateTime<Utc>) -> bool {
        local_date(a) > local_date(b)
    }

    /// One month after receipt (Art. 12(3) sentence 1).
    pub fn response_deadline(sent: DateTime<Utc>) -> DateTime<Utc> {
        period_end(sent, 1)
    }
    /// Maximum extension: two further months (Art. 12(3) sentence 2).
    pub fn max_extension(sent: DateTime<Utc>) -> DateTime<Utc> {
        period_end(sent, 3)
    }
    /// Grace days after the deadline before a reminder is prepared.
    pub const REMINDER_GRACE_DAYS: u64 = 7;
    /// Days after the reminder before a complaint draft is prepared.
    pub const COMPLAINT_AFTER_REMINDER_DAYS: u64 = 14;
    /// Art. 78(2): authority silent for three months.
    pub const AUTHORITY_SILENCE_MONTHS: u32 = 3;

    pub fn reminder_due(deadline: DateTime<Utc>) -> DateTime<Utc> {
        deadline
            .checked_add_days(Days::new(REMINDER_GRACE_DAYS))
            .unwrap_or(deadline)
    }
    pub fn complaint_due(reminded: DateTime<Utc>) -> DateTime<Utc> {
        reminded
            .checked_add_days(Days::new(COMPLAINT_AFTER_REMINDER_DAYS))
            .unwrap_or(reminded)
    }
    pub fn authority_silence(filed: DateTime<Utc>) -> DateTime<Utc> {
        filed
            .checked_add_months(Months::new(AUTHORITY_SILENCE_MONTHS))
            .unwrap_or(filed)
    }
}

/// Generate a short reference like `404ME-7K2Q9F` (no ambiguous characters).
pub fn new_reference() -> String {
    const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    let mut buf = [0u8; 6];
    getrandom::fill(&mut buf).expect("OS random source");
    let s: String = buf
        .iter()
        .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
        .collect();
    format!("404ME-{s}")
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn on(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
        crate::i18n::local_day(NaiveDate::from_ymd_opt(y, m, d).unwrap(), h, min).unwrap()
    }
    fn day(d: DateTime<Utc>) -> String {
        d.with_timezone(&Local).date_naive().to_string()
    }

    /// Counted in local calendar days (RC/1, H4) and moved off days of rest (H5).
    #[test]
    fn deadline_counts_local_days_and_skips_days_of_rest() {
        for (sent, end) in [
            (on(2027, 3, 1, 0, 30), "2027-04-01"),
            (on(2027, 7, 1, 1, 30), "2027-08-02"), // 1 August is a Sunday
            (on(2027, 3, 31, 0, 30), "2027-04-30"),
            (on(2026, 12, 31, 23, 30), "2027-02-01"), // 31 January is a Sunday
            (on(2027, 1, 6, 12, 0), "2027-02-08"),    // Saturday
            (on(2026, 11, 26, 12, 0), "2026-12-28"),  // Boxing Day on a Saturday
            (on(2027, 2, 26, 12, 0), "2027-03-30"),   // Good Friday to Easter Monday
            (on(2027, 4, 6, 12, 0), "2027-05-07"),    // Ascension Day
            (on(2028, 4, 5, 12, 0), "2028-05-05"),
        ] {
            assert_eq!(day(deadlines::response_deadline(sent)), end, "sent {}", day(sent));
        }
    }

    /// The last day belongs to the period (RC/1, H1).
    #[test]
    fn deadline_passes_only_after_its_last_day() {
        let d = on(2027, 4, 1, 12, 0);
        assert!(!deadlines::passed(d, on(2027, 4, 1, 23, 59)));
        assert!(deadlines::passed(d, on(2027, 4, 2, 0, 1)));
        // Stored by an earlier version on a Saturday: runs until Monday.
        let sat = on(2027, 2, 6, 9, 0);
        assert!(!deadlines::passed(sat, on(2027, 2, 8, 20, 0)));
        assert!(deadlines::passed(sat, on(2027, 2, 9, 0, 1)));
    }

    #[test]
    fn deadline_is_one_calendar_month() {
        // February has no 31st: the last day of the month (EDPB 01/2022, example 33).
        let sent = Utc.with_ymd_and_hms(2028, 1, 31, 10, 0, 0).unwrap();
        assert_eq!(
            deadlines::response_deadline(sent).date_naive().to_string(),
            "2028-02-29"
        );
        assert_eq!(deadlines::max_extension(sent).date_naive().to_string(), "2028-05-02");
    }

    #[test]
    fn transitions() {
        assert!(Status::Draft.can_transition(Status::Sent));
        assert!(!Status::Draft.can_transition(Status::Completed));
        assert!(Status::Completed.can_transition(Status::Refound));
        assert!(!Status::Completed.can_transition(Status::Sent));
    }

    fn valid() -> Profile {
        serde_json::from_str(
            r#"{"id":"p","full_name":"Erika Mustermann","address":"Musterstr. 1, 12345 Köln","country":"DE"}"#,
        )
        .unwrap()
    }

    #[test]
    fn profile_validation_names_the_field() {
        let p = valid();
        assert_eq!(p.language, "de", "default language");
        p.validate().unwrap();
        let code = |f: &dyn Fn(&mut Profile)| {
            let mut q = valid();
            f(&mut q);
            q.validate().unwrap_err().code()
        };
        assert_eq!(code(&|q| q.full_name = " E ".into()), Some("fullNameRequired"));
        assert_eq!(code(&|q| q.address = "Ort".into()), Some("addressRequired"));
        assert_eq!(code(&|q| q.country = "DEU".into()), Some("countryCode"));
        assert_eq!(code(&|q| q.language = "xx".into()), Some("language"));
        assert_eq!(code(&|q| q.letter_language = Some("xx".into())), Some("language"));
        let mut q = valid();
        q.letter_language = Some("fr".into());
        q.validate().unwrap();
        assert_eq!(q.letter_language_for("DE"), "fr");
        assert_eq!(valid().letter_language_for("AT"), "de");
    }

    #[test]
    fn names_round_trip() {
        for k in [
            RequestKind::Bundle,
            RequestKind::Access,
            RequestKind::Reminder,
            RequestKind::IdentityReply,
            RequestKind::Complaint,
            RequestKind::Mandate,
            RequestKind::LeakAccess,
            RequestKind::LeakDamages,
        ] {
            assert_eq!(RequestKind::parse(k.as_str()).unwrap(), k);
            assert_eq!(
                k.is_primary(),
                matches!(k, RequestKind::Bundle | RequestKind::Access | RequestKind::LeakAccess)
            );
        }
        assert!(RequestKind::parse("letter").is_err());
        for c in [
            Channel::Smtp,
            Channel::Draft,
            Channel::Letter,
            Channel::WebForm,
            Channel::Portal,
        ] {
            assert_eq!(Channel::parse(c.as_str()).unwrap(), c);
        }
        assert!(Channel::parse("fax").is_err());
        for s in Status::ALL {
            assert_eq!(Status::parse(s.as_str()).unwrap(), s);
            assert_ne!(s.label("en"), format!("status.{}", s.as_str()), "label for {s:?}");
            assert_ne!(s.next_step("en"), format!("next.{}", s.as_str()), "next step for {s:?}");
        }
        let err = Status::parse("lost").unwrap_err();
        assert_eq!(err.detail(), "unknown status lost");
    }

    #[test]
    fn follow_up_deadlines() {
        let d = Utc.with_ymd_and_hms(2026, 3, 1, 0, 0, 0).unwrap();
        assert_eq!(deadlines::reminder_due(d).date_naive().to_string(), "2026-03-08");
        assert_eq!(deadlines::complaint_due(d).date_naive().to_string(), "2026-03-15");
        assert_eq!(deadlines::authority_silence(d).date_naive().to_string(), "2026-06-01");
    }

    #[test]
    fn reference_format() {
        let r = new_reference();
        assert!(r.starts_with("404ME-") && r.len() == 12);
    }
}
