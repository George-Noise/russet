//! The screenshot probe's PURE decision (SPEC §3.15, owner request
//! 2026-12-21): the recency window, the freshest-wins rule, the inclusive
//! boundary, the future-mtime saturation and the candidate-folder set —
//! literal times only (no filesystem, no wall-clock in tests). The
//! production scan that feeds these helpers is a thin `read_dir` +
//! metadata collector on Windows; the non-Windows build answers "nothing"
//! (debt F29) and never runs the prompt.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::super::screenshots::{RECENT_WINDOW, newest_recent_entry, screenshot_candidate_dirs};

/// The probe moment every test measures against (an arbitrary fixed
/// instant; the helpers take `now` as a parameter — the Windows probe
/// reads `SystemTime::now()` inside its own body, tests pass this).
fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(10_000)
}

/// A modification-time stamp `seconds` past the epoch (all test stamps
/// stay BELOW `now()` unless a test deliberately writes a future one).
fn stamp(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

/// One entry as the production scan would collect it.
fn entry(name: &str, seconds: u64) -> (PathBuf, SystemTime) {
    (PathBuf::from(name), stamp(seconds))
}

/// The owner's window is ONE MINUTE (2026-12-21: "if the user made a
/// screenshot within the last minute") — pinned so it cannot drift.
#[test]
fn the_recency_window_is_one_minute() {
    assert_eq!(RECENT_WINDOW, Duration::from_secs(60));
}

/// A screenshot modified 30 s before the probe moment is fresh: the
/// prompt has a path to offer.
#[test]
fn a_screenshot_written_within_the_last_minute_is_taken() {
    let entries = vec![entry("/shots/Screenshot (1).png", 9_970)];
    let fresh = newest_recent_entry(&entries, now());

    assert_eq!(
        fresh.as_deref(),
        Some(Path::new("/shots/Screenshot (1).png"))
    );
}

/// The boundary is INCLUSIVE — exactly one minute old still counts
/// ("within the last minute"); a second over is out.
#[test]
fn a_screenshot_exactly_the_window_old_is_still_fresh_but_a_second_over_is_not() {
    let boundary = vec![entry("/shots/Screenshot (2).png", 9_940)];
    let over = vec![entry("/shots/Screenshot (2).png", 9_939)];

    assert!(newest_recent_entry(&boundary, now()).is_some());
    assert!(newest_recent_entry(&over, now()).is_none());
}

/// An older screenshot never triggers the prompt — the whole point of
/// the window.
#[test]
fn a_screenshot_older_than_the_window_is_not_taken() {
    let entries = vec![entry("/shots/Screenshot (3).png", 5_000)];
    let fresh = newest_recent_entry(&entries, now());

    assert_eq!(fresh, None);
}

/// Of several fresh shots the NEWEST wins (the user edits what he just
/// took, not the first shot the scan happens to meet).
#[test]
fn the_freshest_of_several_fresh_screenshots_wins() {
    let entries = vec![
        entry("/shots/Screenshot (4).png", 4_000),
        entry("/shots/Screenshot (5).png", 9_950),
        entry("/shots/Screenshot (6).png", 9_990),
    ];
    let fresh = newest_recent_entry(&entries, now());

    assert_eq!(
        fresh.as_deref(),
        Some(Path::new("/shots/Screenshot (6).png"))
    );
}

/// An mtime in the FUTURE of the probe moment (a lagging clock when the
/// shot was written) saturates to zero elapsed and counts as fresh — a
/// just-written file is exactly what the feature looks for.
#[test]
fn a_future_modification_time_counts_as_fresh() {
    let entries = vec![entry("/shots/Screenshot (7).png", 10_005)];
    let fresh = newest_recent_entry(&entries, now());

    assert!(fresh.is_some());
}

/// The Windows candidate set: the default Win+PrintScreen / Snipping
/// Tool auto-save folder and the OneDrive redirect (the most common
/// reason the default path is empty). Built with the same `join` chain
/// the expectation uses, so the comparison is separator-fair on every
/// host — the pinned content is the FOLDER NAMES.
#[test]
fn the_probe_scans_the_pictures_and_onedrive_screenshot_folders() {
    let profile = Path::new("/users/me");
    let dirs = screenshot_candidate_dirs(profile);

    assert_eq!(
        dirs,
        vec![
            Path::new("/users/me").join("Pictures").join("Screenshots"),
            Path::new("/users/me")
                .join("OneDrive")
                .join("Pictures")
                .join("Screenshots"),
        ]
    );
}

/// The non-Windows stub (debt F29): the probe answers "nothing" and
/// takes NO clock argument — the wall-clock read lives inside the
/// Windows probe. The web launch crash (2026-12-22): the old shared
/// call site passed `SystemTime::now()` as the stub's ARGUMENT, and on
/// wasm32 std::time is unimplemented, so the panic fired BEFORE the
/// stub body could run. The no-argument signature pins that call-site
/// hazard shut (this test could not even compile against the old one).
#[cfg(not(windows))]
#[test]
fn the_non_windows_stub_answers_none_without_a_clock() {
    assert_eq!(crate::file_io::find_recent_screenshot(), None);
}
