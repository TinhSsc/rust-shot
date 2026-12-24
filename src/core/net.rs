use std::{
    ffi::c_void,
    fs::OpenOptions,
    io::{Seek, SeekFrom, Write},
    path::Path,
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpError {
    UnsupportedUrl,
    Network,
    Timeout,
    TooLarge,
    Cancelled,
    Io,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn parse_url(url: &str) -> Result<(String, String), HttpError> {
    let rest = url
        .strip_prefix("https://")
        .ok_or(HttpError::UnsupportedUrl)?;
    if rest.is_empty() || rest.contains(['@', '#', '?', ' ']) {
        return Err(HttpError::UnsupportedUrl);
    }
    let (host, path) = match rest.split_once('/') {
        Some((host, path)) => (host, format!("/{path}")),
        None => (rest, "/".to_owned()),
    };
    if host.is_empty()
        || host.contains(':')
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return Err(HttpError::UnsupportedUrl);
    }
    Ok((host.to_owned(), path))
}

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

struct Session {
    _session: Handle,
    _connect: Handle,
    request: Handle,
}

fn open(url: &str, timeout_ms: i32) -> Result<Session, HttpError> {
    let (host, path) = parse_url(url)?;
    let agent = wide("rust-shot/1");
    let host_w = wide(&host);
    let path_w = wide(&path);
    let verb_w = wide("GET");
    let session = unsafe {
        WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    if session.is_null() {
        return Err(HttpError::Network);
    }
    let session = Handle(session);
    unsafe {
        if WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms) == 0 {
            return Err(HttpError::Network);
        }
    }
    let connect = unsafe { WinHttpConnect(session.0, host_w.as_ptr(), 443, 0) };
    if connect.is_null() {
        return Err(HttpError::Network);
    }
    let connect = Handle(connect);
    let request = unsafe {
        WinHttpOpenRequest(
            connect.0,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    };
    if request.is_null() {
        return Err(HttpError::Network);
    }
    let request = Handle(request);
    let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
    unsafe {
        WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &policy as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
    Ok(Session {
        _session: session,
        _connect: connect,
        request,
    })
}

fn send(session: &Session, started: Instant, total: Duration) -> Result<u32, HttpError> {
    send_range(session, started, total, None)
}

/// Sends a GET, optionally asking for `Range: bytes=<from>-`.
/// Returns the HTTP status so the caller can tell a partial (206) reply from
/// a full (200) reply when the server ignores Range.
fn send_range(
    session: &Session,
    started: Instant,
    total: Duration,
    range_from: Option<u64>,
) -> Result<u32, HttpError> {
    let header = range_from.map(|from| wide(&format!("Range: bytes={from}-")));
    let (headers, headers_len) = match header.as_ref() {
        Some(h) => (h.as_ptr(), (h.len() - 1) as u32),
        None => (ptr::null(), 0),
    };
    if unsafe {
        WinHttpSendRequest(
            session.request.0,
            headers,
            headers_len,
            ptr::null(),
            0,
            0,
            0,
        )
    } == 0
    {
        return Err(if started.elapsed() >= total {
            HttpError::Timeout
        } else {
            HttpError::Network
        });
    }
    if unsafe { WinHttpReceiveResponse(session.request.0, ptr::null_mut()) } == 0 {
        return Err(if started.elapsed() >= total {
            HttpError::Timeout
        } else {
            HttpError::Network
        });
    }
    let mut status = 0u32;
    let mut status_len = std::mem::size_of::<u32>() as u32;
    let queried = unsafe {
        WinHttpQueryHeaders(
            session.request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut status as *mut u32 as *mut c_void,
            &mut status_len,
            ptr::null_mut(),
        )
    };
    if queried == 0 {
        return Err(HttpError::Network);
    }
    let ok = if range_from.is_some() {
        status == 200 || status == 206
    } else {
        status == 200
    };
    if !ok {
        return Err(HttpError::Network);
    }
    Ok(status)
}

fn content_length(session: &Session) -> Option<u64> {
    let mut len = 0u64;
    let mut size = std::mem::size_of::<u64>() as u32;
    let ok = unsafe {
        WinHttpQueryHeaders(
            session.request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64,
            ptr::null(),
            &mut len as *mut u64 as *mut c_void,
            &mut size,
            ptr::null_mut(),
        )
    };
    (ok != 0 && len > 0).then_some(len)
}

fn read_chunk(session: &Session, buffer: &mut [u8]) -> Result<usize, HttpError> {
    let mut read = 0u32;
    let ok = unsafe {
        WinHttpReadData(
            session.request.0,
            buffer.as_mut_ptr() as *mut c_void,
            buffer.len() as u32,
            &mut read,
        )
    };
    if ok == 0 {
        return Err(HttpError::Network);
    }
    Ok(read as usize)
}

fn read_body(
    session: &Session,
    max_bytes: usize,
    total: Duration,
    started: Instant,
) -> Result<Vec<u8>, HttpError> {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        if started.elapsed() >= total {
            return Err(HttpError::Timeout);
        }
        let read = read_chunk(session, &mut buffer)?;
        if read == 0 {
            break;
        }
        if bytes.len() + read > max_bytes {
            return Err(HttpError::TooLarge);
        }
        bytes.extend_from_slice(&buffer[..read]);
    }
    Ok(bytes)
}

pub fn get(
    url: &str,
    max_bytes: usize,
    timeout_ms: i32,
    total_timeout: Duration,
) -> Result<Vec<u8>, HttpError> {
    let started = Instant::now();
    let session = open(url, timeout_ms)?;
    send(&session, started, total_timeout)?;
    read_body(&session, max_bytes, total_timeout, started)
}

#[cfg(test)]
pub fn download_to_file(
    url: &str,
    dest: &Path,
    timeout_ms: i32,
    total_timeout: Duration,
    progress: &mut dyn FnMut(u64, Option<u64>),
    cancel: &AtomicBool,
) -> Result<u64, HttpError> {
    download_to_file_resumable(url, dest, 0, timeout_ms, total_timeout, progress, cancel)
}

/// Downloads a file, continuing from `resume_from` bytes already present in `dest`.
///
/// If the server ignores `Range` and answers 200, the file is restarted from 0
/// in the same request. On any error the existing bytes are left untouched so
/// the next attempt can resume again.
pub fn download_to_file_resumable(
    url: &str,
    dest: &Path,
    resume_from: u64,
    timeout_ms: i32,
    total_timeout: Duration,
    progress: &mut dyn FnMut(u64, Option<u64>),
    cancel: &AtomicBool,
) -> Result<u64, HttpError> {
    if cancel.load(Ordering::Acquire) {
        return Err(HttpError::Cancelled);
    }
    let started = Instant::now();
    let session = open(url, timeout_ms)?;
    let status = send_range(
        &session,
        started,
        total_timeout,
        (resume_from > 0).then_some(resume_from),
    )?;
    // 200 means the server ignored Range and is sending the whole file.
    let start = if status == 206 { resume_from } else { 0 };
    let remaining = content_length(&session);
    let total = remaining.map(|len| start + len);
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(start == 0)
        .open(dest)
        .map_err(|_| HttpError::Io)?;
    if start > 0 {
        file.seek(SeekFrom::Start(start))
            .map_err(|_| HttpError::Io)?;
    }
    let mut buffer = vec![0u8; 64 * 1024];
    let mut received = 0u64;
    progress(start, total);
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(HttpError::Cancelled);
        }
        if started.elapsed() >= total_timeout {
            return Err(HttpError::Timeout);
        }
        let read = read_chunk(&session, &mut buffer)?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read]).map_err(|_| HttpError::Io)?;
        received += read as u64;
        progress(start + received, total);
    }
    file.flush().map_err(|_| HttpError::Io)?;
    if let Some(len) = remaining {
        if received != len {
            return Err(HttpError::Network);
        }
    }
    Ok(start + received)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_parser_only_allows_fixed_https_urls() {
        assert_eq!(
            parse_url("https://tinhssc.github.io/rust-shot/RustShot-beta.appinstaller").unwrap(),
            (
                "tinhssc.github.io".to_owned(),
                "/rust-shot/RustShot-beta.appinstaller".to_owned()
            )
        );
        assert_eq!(
            parse_url("http://tinhssc.github.io/rust-shot/x"),
            Err(HttpError::UnsupportedUrl)
        );
        assert_eq!(
            parse_url("https://user@tinhssc.github.io/x"),
            Err(HttpError::UnsupportedUrl)
        );
        assert_eq!(
            parse_url("https://tinhssc.github.io:8443/x"),
            Err(HttpError::UnsupportedUrl)
        );
        assert_eq!(parse_url("https:///x"), Err(HttpError::UnsupportedUrl));
    }
}
