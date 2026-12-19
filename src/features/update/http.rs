use crate::core::update::UpdateError;
use std::{
    ffi::c_void,
    ptr,
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn parse_url(url: &str) -> Result<(String, String), UpdateError> {
    let rest = url
        .strip_prefix("https://")
        .ok_or(UpdateError::UnsupportedUrl)?;
    if rest.is_empty() || rest.contains(['@', '#', '?', ' ']) {
        return Err(UpdateError::UnsupportedUrl);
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
        return Err(UpdateError::UnsupportedUrl);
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

fn open(url: &str, timeout_ms: i32) -> Result<Session, UpdateError> {
    let (host, path) = parse_url(url)?;
    let agent = wide("rust-shot-update/1");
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
        return Err(UpdateError::Network);
    }
    let session = Handle(session);
    unsafe {
        if WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms) == 0 {
            return Err(UpdateError::Network);
        }
    }
    let connect = unsafe { WinHttpConnect(session.0, host_w.as_ptr(), 443, 0) };
    if connect.is_null() {
        return Err(UpdateError::Network);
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
        return Err(UpdateError::Network);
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

fn send(session: &Session, started: Instant, total: Duration) -> Result<(), UpdateError> {
    if unsafe { WinHttpSendRequest(session.request.0, ptr::null(), 0, ptr::null(), 0, 0, 0) } == 0 {
        return Err(if started.elapsed() >= total {
            UpdateError::Timeout
        } else {
            UpdateError::Network
        });
    }
    if unsafe { WinHttpReceiveResponse(session.request.0, ptr::null_mut()) } == 0 {
        return Err(if started.elapsed() >= total {
            UpdateError::Timeout
        } else {
            UpdateError::Network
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
    if queried == 0 || status != 200 {
        return Err(UpdateError::Network);
    }
    Ok(())
}

fn read_body(
    session: &Session,
    max_bytes: usize,
    total: Duration,
    started: Instant,
) -> Result<Vec<u8>, UpdateError> {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        if started.elapsed() >= total {
            return Err(UpdateError::Timeout);
        }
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
            return Err(if started.elapsed() >= total {
                UpdateError::Timeout
            } else {
                UpdateError::Network
            });
        }
        if read == 0 {
            break;
        }
        if bytes.len() + read as usize > max_bytes {
            return Err(UpdateError::TooLarge);
        }
        bytes.extend_from_slice(&buffer[..read as usize]);
    }
    Ok(bytes)
}

pub fn get(
    url: &str,
    max_bytes: usize,
    timeout_ms: i32,
    total_timeout: Duration,
) -> Result<Vec<u8>, UpdateError> {
    let started = Instant::now();
    let session = open(url, timeout_ms)?;
    send(&session, started, total_timeout)?;
    read_body(&session, max_bytes, total_timeout, started)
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
            Err(UpdateError::UnsupportedUrl)
        );
        assert_eq!(
            parse_url("https://user@tinhssc.github.io/x"),
            Err(UpdateError::UnsupportedUrl)
        );
        assert_eq!(
            parse_url("https://tinhssc.github.io:8443/x"),
            Err(UpdateError::UnsupportedUrl)
        );
        assert_eq!(parse_url("https:///x"), Err(UpdateError::UnsupportedUrl));
    }
}
