//! The properties behind each fuzz target, shared with the seed replay test: arbitrary bytes
//! never panic, parsing terminates, and every parsed filename starts with `/`.

use chrono::{FixedOffset, Utc};
use gnarl_formats::commitlog::LogSource;
use gnarl_formats::formats::{apache, custom, cvs_exp, git, hg, svn};
use gnarl_formats::{CommitLog, LogSettings, RCommit, SeekLog, SeekLogError};
use gnarl_util::timeparse::parse_date_time_tz;
use std::sync::Arc;

/// Never exists, so the constructors open nothing and run no VCS command.
const NO_LOG: &str = "/nonexistent/gnarl-fuzz";

fn parse<L: CommitLog>(new: fn(&str, Arc<LogSettings>) -> Result<L, SeekLogError>, data: &[u8]) {
    let mut log = new(NO_LOG, Arc::new(LogSettings::default())).expect("nothing to read");
    let base = log.base_mut();
    base.logf = Some(LogSource::Seek(SeekLog::from_bytes(data.to_vec())));
    base.seekable = true;
    base.success = true;
    // Every call reads at least one line, so more calls than this means it is stuck.
    for _ in 0..data.len() + 2 {
        if log.is_finished() {
            return;
        }
        let mut commit = RCommit::default();
        if log.next_commit(&mut commit, true) {
            for file in &commit.files {
                assert!(file.filename.starts_with('/'), "{:?}", file.filename);
            }
        }
    }
    panic!("parser did not finish");
}

pub fn custom(data: &[u8]) {
    parse(custom::CustomLog::new, data);
}

pub fn git(data: &[u8]) {
    parse(git::GitCommitLog::new, data);
}

pub fn apache(data: &[u8]) {
    parse(apache::ApacheCombinedLog::new, data);
}

pub fn hg(data: &[u8]) {
    parse(hg::MercurialLog::new, data);
}

pub fn svn(data: &[u8]) {
    parse(svn::SVNCommitLog::new, data);
}

pub fn cvs_exp(data: &[u8]) {
    parse(cvs_exp::CVSEXPCommitLog::new, data);
}

/// Pinned zones, so a crashing input reproduces regardless of `TZ`.
pub fn timeparse(data: &[u8]) {
    parse_date_time_tz(data, &Utc);
    parse_date_time_tz(data, &FixedOffset::east_opt(13 * 3600).expect("in range"));
}
