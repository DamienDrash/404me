//! Export of a complaint dossier (ZIP) with letters, raw mails and a timeline.

use std::io::Write;
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;

use crate::error::{Error, Result};
use chrono::{DateTime, Utc};

use crate::i18n::{fmt_date, t, tf};
use crate::model::Request;
use crate::store::{Event, Evidence};

pub struct DossierInput<'a> {
    pub case: &'a Request,
    pub related: &'a [Request],
    pub events: &'a [Event],
    /// Evidence with its content.
    pub evidence: &'a [(Evidence, Vec<u8>)],
    pub broker_name: &'a str,
    /// Language of the timeline and letter headers.
    pub lang: &'a str,
    /// Readable, dated history (see `Engine::case_timeline`).
    pub timeline: &'a [(DateTime<Utc>, String)],
    /// Current listing state of this broker, already worded (see docs/DASHBOARD.md).
    pub state: Option<String>,
}

pub fn timeline_markdown(d: &DossierInput<'_>) -> String {
    let l = d.lang;
    let title = tf(
        l,
        "dossier.title",
        &[("ref", &d.case.reference), ("broker", d.broker_name)],
    );
    let state = d
        .state
        .as_ref()
        .map(|st| format!("**{}:** {}\n\n", t(l, "dossier.state"), st))
        .unwrap_or_default();
    let mut s = format!(
        "# {title}\n\n{state}| {} | {} |\n|---|---|\n",
        t(l, "dossier.col_date"),
        t(l, "dossier.col_event")
    );
    for (at, text) in d.timeline {
        s.push_str(&format!("| {} | {} |\n", fmt_date(*at, l), text.replace('|', "\\|")));
    }
    s.push_str(&format!(
        "\n## {}\n\n| {} | {} | {} |\n|---|---|---|\n",
        t(l, "dossier.log"),
        t(l, "dossier.col_time"),
        t(l, "dossier.col_event"),
        t(l, "dossier.col_details")
    ));
    for e in d.events {
        let details = e.payload.to_string().replace('|', "\\|");
        s.push_str(&format!(
            "| {} | {} | {} |\n",
            e.at.format("%Y-%m-%d %H:%M"),
            e.kind,
            details
        ));
    }
    s.push_str(&format!("\n## {}\n\n", t(l, "dossier.letters")));
    for r in std::iter::once(d.case).chain(d.related.iter()) {
        s.push_str(&format!(
            "- {} `{}` ({}) – {}\n",
            r.sent_at
                .map(|t| t.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| t(l, "dossier.not_sent")),
            r.reference,
            r.kind.as_str(),
            r.subject
        ));
    }
    s
}

pub fn export(d: &DossierInput<'_>, out_dir: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(out_dir)?;
    let path = out_dir.join(format!("{}-dossier.zip", d.case.reference));
    let file = std::fs::File::create(&path)?;
    let mut zip = zip::ZipWriter::new(file);
    let opt = SimpleFileOptions::default();
    let z = |e: zip::result::ZipError| Error::Io(std::io::Error::other(e));
    zip.start_file("00-timeline.md", opt).map_err(z)?;
    zip.write_all(timeline_markdown(d).as_bytes())?;
    for (i, r) in std::iter::once(d.case).chain(d.related.iter()).enumerate() {
        zip.start_file(format!("{:02}-{}-{}.txt", i + 1, r.kind.as_str(), r.reference), opt)
            .map_err(z)?;
        zip.write_all(
            format!(
                "{}: {}\n{}: {}\n\n{}",
                t(d.lang, "dossier.subject"),
                r.subject,
                t(d.lang, "dossier.to"),
                r.recipient.clone().unwrap_or_default(),
                r.body
            )
            .as_bytes(),
        )?;
    }
    for (e, bytes) in d.evidence {
        let name = Path::new(&e.path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| e.id.clone());
        zip.start_file(format!("evidence/{name}"), opt).map_err(z)?;
        zip.write_all(bytes)?;
    }
    zip.finish().map_err(z)?;
    Ok(path)
}
