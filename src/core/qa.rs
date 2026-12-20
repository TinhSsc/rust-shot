pub fn id() -> Option<String> {
    std::env::var("RUST_SHOT_QA")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn active() -> bool {
    id().is_some()
}

/// QA-only fault injection: `RUST_SHOT_QA_FAIL` holds comma-separated tokens
/// such as `NO_TRAY` or `NO_HOTKEY` so fallback paths can be exercised on CI.
pub fn simulated_failure(token: &str) -> bool {
    if !active() {
        return false;
    }
    std::env::var("RUST_SHOT_QA_FAIL")
        .ok()
        .is_some_and(|v| v.split(',').any(|t| t.trim().eq_ignore_ascii_case(token)))
}
