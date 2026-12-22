//! The screenshot probe behind the STARTUP PROMPT (owner request
//! 2026-12-21, SPEC §3.15): "if the user made a screenshot within the
//! last minute, ask on app open whether to edit it". The probe runs ONCE
//! at launch (`App::new_with` → [`find_recent_screenshot`]); the answer
//! parks in `App::startup_prompt` and the modal in `app/dialogs.rs`
//! renders the question.
//!
//! The probe is FILESYSTEM-ONLY (no new dependencies — the approval flow
//! applies to any crate): it scans the known Windows screenshot folders —
//! `%USERPROFILE%\Pictures\Screenshots` (where Win+PrintScreen and the
//! Snipping Tool's auto-save write) plus the common OneDrive known-folder
//! redirect — and answers with the NEWEST image whose modification time
//! falls within the window. The decision itself is the pure
//! [`newest_recent_entry`] (tested with literal times — no filesystem, no
//! wall-clock in tests); the production scan only collects entries and
//! hands them over.
//!
//! Platform reach: Windows ONLY for now (owner request 2026-12-21 —
//! "Windows only for now"); Linux and macOS are the recorded
//! debt F29. The non-Windows stub answers "nothing" unconditionally, so
//! the shared call sites compile unchanged. Clipboard-only shots (the
//! Snipping Tool without auto-save never writes a file) are NOT seen —
//! seeing them would need the Windows clipboard API (a dependency).
//!
//! The WALL-CLOCK read lives INSIDE the Windows probe's body — never at
//! a shared call site. On wasm32-unknown-unknown std::time is
//! unimplemented: `SystemTime::now()` / `Instant::now()` panic with
//! "time not implemented on this platform", and an unhandled Rust panic
//! in wasm compiles to the JS trap "unreachable executed" that kills
//! the app before any UI renders. The 2026-12-22 web launch crash was
//! exactly that: `App::new_with` passed `SystemTime::now()` as the
//! probe's ARGUMENT, and Rust evaluates arguments at the call site
//! BEFORE the (non-Windows) stub body could answer "nothing" — the
//! stub's cfg half never protected the argument. The probe now takes no
//! clock argument; the pure [`newest_recent_entry`] keeps the injected
//! `now` (the tests pin it with literal times).

// `PathBuf` serves every cfg half (the stub's signature included);
// `Path`/`Duration`/`SystemTime` are the cfg'd-out helpers' types — on
// a non-Windows non-test build they would otherwise sit unused.
#[cfg(any(windows, test))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(any(windows, test))]
use std::time::{Duration, SystemTime};

/// How fresh a screenshot must be to trigger the startup prompt (owner
/// request 2026-12-21: "made a screenshot within the last minute").
/// Compiled for Windows (the
/// probe reads it) and for tests (the window is pinned against literals)
/// — on the other non-test platforms nothing consumes it (debt F29).
#[cfg(any(windows, test))]
pub(crate) const RECENT_WINDOW: Duration = Duration::from_secs(60);

/// The candidate screenshot folders of one user profile (Windows): the
/// default Win+PrintScreen / Snipping Tool auto-save location, and the
/// OneDrive redirect of the same folder (OneDrive "backup" moves the
/// Pictures known folder under the profile's OneDrive root — the most
/// common reason the default path is empty). Pure — tested. The
/// `any(windows, test)` gate mirrors [`RECENT_WINDOW`]'s reach: the
/// production consumer is the Windows probe, the test consumer is the
/// candidate list's own test.
#[cfg(any(windows, test))]
pub(crate) fn screenshot_candidate_dirs(user_profile: &Path) -> Vec<PathBuf> {
    vec![
        user_profile.join("Pictures").join("Screenshots"),
        user_profile
            .join("OneDrive")
            .join("Pictures")
            .join("Screenshots"),
    ]
}

/// The pure decision (SPEC §3.15): the NEWEST entry whose modification
/// time falls within [`RECENT_WINDOW`] of `now`. An mtime in the FUTURE
/// of `now` counts as fresh (a clock that lagged when the shot was
/// written still means "just now" — `duration_since` fails and saturates
/// to zero, and a just-written file is exactly what the feature looks
/// for). Ties are impossible in practice (NTFS mtime resolution is 100 ns
/// and a scan never produces two equal stamps); a tie keeps the later
/// scan entry. The `any(windows, test)` gate mirrors
/// [`screenshot_candidate_dirs`]'s reach (the Windows probe consumes it,
/// the tests pin it).
#[cfg(any(windows, test))]
pub(crate) fn newest_recent_entry(
    entries: &[(PathBuf, SystemTime)],
    now: SystemTime,
) -> Option<PathBuf> {
    entries
        .iter()
        .filter(|(_, mtime)| now.duration_since(*mtime).unwrap_or(Duration::ZERO) <= RECENT_WINDOW)
        .max_by_key(|(_, mtime)| *mtime)
        .map(|(path, _)| path.clone())
}

/// The image extensions the probe accepts — the §3.7 Open filter's set
/// (screenshots are PNG by default; the rest costs one match arm).
/// Windows-only: the production consumer is [`find_recent_screenshot`]'s
/// scan.
#[cfg(windows)]
fn is_image_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "bmp"
            )
        })
}

/// The production probe (Windows): reads the wall clock HERE in its own
/// body (never at the shared call site — see the module doc's web-crash
/// note), collects every image file of the candidate folders with its
/// modification time and answers [`newest_recent_entry`]. A missing or
/// unreadable folder contributes
/// nothing (no OneDrive, no auto-save — the scan stays silent); a failed
/// metadata read skips just that file. The USERPROFILE env var is the
/// probe's only key — its absence answers "nothing" (never a panic; the
/// §3.7 error rule).
#[cfg(windows)]
pub(crate) fn find_recent_screenshot() -> Option<PathBuf> {
    let now = SystemTime::now();
    let Some(profile) = std::env::var_os("USERPROFILE").map(PathBuf::from) else {
        return None;
    };
    let mut entries = Vec::new();
    for dir in screenshot_candidate_dirs(&profile) {
        let Ok(read) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in read.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let path = entry.path();
            if !is_image_extension(&path) {
                continue;
            }
            if let Ok(mtime) = meta.modified() {
                entries.push((path, mtime));
            }
        }
    }
    newest_recent_entry(&entries, now)
}

/// The non-Windows stub (debt F29 — Linux and macOS are future work by
/// the owner's explicit sequencing, 2026-12-21): the probe answers
/// "nothing", takes NO clock argument (the 2026-12-22 web launch crash
/// existed because the call site did pass one — see the module doc) and
/// the startup prompt never fires there.
#[cfg(not(windows))]
pub(crate) fn find_recent_screenshot() -> Option<PathBuf> {
    None
}
