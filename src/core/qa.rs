pub fn id() -> Option<String> {
    std::env::var("RUST_SHOT_QA")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn active() -> bool {
    id().is_some()
}
