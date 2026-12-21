use crate::core::net::{self, HttpError};
use crate::core::update::UpdateError;
use std::time::Duration;

fn map(e: HttpError) -> UpdateError {
    match e {
        HttpError::UnsupportedUrl => UpdateError::UnsupportedUrl,
        HttpError::Timeout => UpdateError::Timeout,
        HttpError::TooLarge => UpdateError::TooLarge,
        _ => UpdateError::Network,
    }
}

pub fn get(
    url: &str,
    max_bytes: usize,
    timeout_ms: i32,
    total_timeout: Duration,
) -> Result<Vec<u8>, UpdateError> {
    net::get(url, max_bytes, timeout_ms, total_timeout).map_err(map)
}
