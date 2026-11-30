//! Dashboard: where the person is listed, progress, and history.
//!
//! Principle (docs/DASHBOARD.md): a state is only shown when stored evidence
//! supports it – a finding, or a broker's reply. A sent request proves nothing
//! about a listing, and silence proves no deletion. Everything here is derived
//! from requests, events and findings; there is no separate table, so the
//! history is replayed from the event log and always matches the cases.

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::model::Status;

/// How a completed case ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The broker deleted, blocked or suppressed the data.
    Deleted,
    /// The broker states that it holds no data about the person.
    NoData,
}

impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deleted => "deleted",
            Self::NoData => "no_data",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "deleted" => Some(Self::Deleted),
            "no_data" => Some(Self::NoData),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListingState {
    /// Contacted (or drafted), nothing known yet.
    Unknown,
    /// Evidence of a listing, no request on the way yet.
    Listed,
    /// Evidence of a listing and an open request.
    InProgress,
    /// Broker confirmed deletion.
    Removed,
    /// Broker states it holds no data.
    NotListed,
    /// Found again after a completed case.
    ListedAgain,
    /// Rejected, overdue, reminded, complaint or escalated.
    Stuck,
}

impl ListingState {
    pub const ALL: [ListingState; 7] = [
        Self::Unknown,
        Self::Listed,
        Self::InProgress,
        Self::Removed,
        Self::NotListed,
        Self::ListedAgain,
        Self::Stuck,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Listed => "listed",
            Self::InProgress => "in_progress",
            Self::Removed => "removed",
            Self::NotListed => "not_listed",
            Self::ListedAgain => "listed_again",
            Self::Stuck => "stuck",
        }
    }
    pub fn label(self, lang: &str) -> String {
        crate::i18n::t(lang, &format!("listing.{}", self.as_str()))
    }
    /// Counts towards progress: the broker no longer has (or never had) data.
    pub fn is_done(self) -> bool {
        matches!(self, Self::Removed | Self::NotListed)
    }
}

/// State of one broker at a point in time, from the facts known then.
///
/// `status` is the latest primary case's status (None = no case yet),
/// `outcome` how it ended if completed, `listed_evidence` whether a finding or
/// a broker reply shows the data is (still) there.
pub fn listing_state(status: Option<Status>, outcome: Option<Outcome>, listed_evidence: bool) -> ListingState {
    match status {
        None => {
            if listed_evidence {
                ListingState::Listed
            } else {
                ListingState::Unknown
            }
        }
        Some(Status::Refound) => ListingState::ListedAgain,
        Some(Status::Completed) => match outcome {
            Some(Outcome::NoData) => ListingState::NotListed,
            _ => ListingState::Removed,
        },
        Some(
            Status::Rejected
            | Status::Overdue
            | Status::Reminded
            | Status::ComplaintDrafted
            | Status::ComplaintFiled
            | Status::Escalated,
        ) => ListingState::Stuck,
        Some(Status::Draft | Status::Sent | Status::Query) => {
            if listed_evidence {
                ListingState::InProgress
            } else {
                ListingState::Unknown
            }
        }
    }
}

/// Where a state comes from – shown next to it ("according to …").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    /// "finding", "reply", "user", "status" or "none".
    pub kind: String,
    pub at: Option<DateTime<Utc>>,
    /// URL of a finding, if any.
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokerRow {
    pub profile_id: String,
    pub broker_id: String,
    pub broker_name: String,
    pub country: String,
    pub case_id: Option<String>,
    pub reference: Option<String>,
    pub status: Option<Status>,
    pub state: ListingState,
    pub state_label: String,
    /// When the current state began.
    pub since: Option<DateTime<Utc>>,
    pub source: Source,
    pub next_step: Option<String>,
    pub due: Option<DateTime<Utc>>,
    /// Removed/not listed: when to search again.
    pub recheck_at: Option<DateTime<Utc>>,
    pub contacted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryPoint {
    /// Monday of the week (end-of-week state is counted).
    pub week: NaiveDate,
    pub counts: Vec<(ListingState, usize)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedItem {
    pub at: DateTime<Utc>,
    pub profile_id: String,
    pub broker_id: String,
    pub broker_name: String,
    pub reference: String,
    pub case_id: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Totals {
    pub counts: Vec<(ListingState, usize)>,
    /// Brokers to which a request was actually sent.
    pub contacted: usize,
    /// Removed + not listed.
    pub done: usize,
    /// Brokers that need the user's attention (stuck or listed again).
    pub attention: usize,
    /// done / contacted, None when nothing was sent yet. Always shown with the numbers.
    pub progress: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dashboard {
    pub generated_at: DateTime<Utc>,
    pub profile_id: Option<String>,
    pub totals: Totals,
    pub brokers: Vec<BrokerRow>,
    pub history: Vec<HistoryPoint>,
    pub feed: Vec<FeedItem>,
    pub recheck_months: u32,
}

pub fn totals(rows: &[BrokerRow]) -> Totals {
    let counts: Vec<(ListingState, usize)> = ListingState::ALL
        .iter()
        .map(|s| (*s, rows.iter().filter(|r| r.state == *s).count()))
        .collect();
    let contacted = rows.iter().filter(|r| r.contacted).count();
    let done = rows.iter().filter(|r| r.state.is_done()).count();
    let attention = rows
        .iter()
        .filter(|r| matches!(r.state, ListingState::Stuck | ListingState::ListedAgain))
        .count();
    Totals {
        counts,
        contacted,
        done,
        attention,
        progress: (contacted > 0).then(|| done as f64 / contacted as f64),
    }
}

/// Monday 00:00 UTC of the week containing `d`.
pub fn week_start(d: DateTime<Utc>) -> NaiveDate {
    let day = d.date_naive();
    day - Duration::days(day.weekday().num_days_from_monday() as i64)
}

/// Weeks from the week of `first` up to and including the week of `now`.
pub fn weeks(first: DateTime<Utc>, now: DateTime<Utc>) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    let mut w = week_start(first);
    let last = week_start(now);
    while w <= last {
        out.push(w);
        w += Duration::days(7);
    }
    out
}

/// End of a week (exclusive bound): next Monday 00:00 UTC.
pub fn week_end(w: NaiveDate) -> DateTime<Utc> {
    (w + Duration::days(7))
        .and_hms_opt(0, 0, 0)
        .expect("valid time")
        .and_utc()
}

/// Add calendar months (day clamped to the month's end).
pub fn add_months(d: DateTime<Utc>, months: u32) -> DateTime<Utc> {
    d.checked_add_months(chrono::Months::new(months)).unwrap_or(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_decides_the_state() {
        use ListingState::*;
        assert_eq!(listing_state(None, None, false), Unknown);
        assert_eq!(listing_state(None, None, true), Listed);
        assert_eq!(listing_state(Some(Status::Sent), None, false), Unknown);
        assert_eq!(listing_state(Some(Status::Sent), None, true), InProgress);
        assert_eq!(
            listing_state(Some(Status::Completed), Some(Outcome::Deleted), false),
            Removed
        );
        assert_eq!(listing_state(Some(Status::Completed), None, false), Removed);
        assert_eq!(
            listing_state(Some(Status::Completed), Some(Outcome::NoData), false),
            NotListed
        );
        assert_eq!(listing_state(Some(Status::Refound), None, true), ListedAgain);
        for s in [
            Status::Rejected,
            Status::Overdue,
            Status::ComplaintFiled,
            Status::Escalated,
        ] {
            assert_eq!(listing_state(Some(s), None, false), Stuck);
        }
    }

    #[test]
    fn weeks_start_on_monday() {
        let d = DateTime::parse_from_rfc3339("2026-11-26T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc); // Thursday
        assert_eq!(week_start(d).to_string(), "2026-11-23");
        let now = d + Duration::days(10);
        assert_eq!(weeks(d, now).len(), 2);
        assert_eq!(week_end(week_start(d)).to_rfc3339(), "2026-11-30T00:00:00+00:00");
    }
}
