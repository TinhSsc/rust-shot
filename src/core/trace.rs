use crate::core::icons::Icon;
use crate::Region;
use eframe::egui::{Pos2, Response};
use std::{cell::RefCell, fmt::Write as _, fs::OpenOptions, io::Write as _, time::Instant};
#[derive(Default)]
pub(crate) struct Trace {
    pub(crate) file: Option<std::fs::File>,
    pub(crate) start: Option<Instant>,
    pub(crate) frame: usize,
    pub(crate) current: Option<String>,
    pub(crate) previous: String,
    pub(crate) border: Option<(bool, Option<Region>)>,
}

thread_local! {
    static LOG: RefCell<Option<Trace>> = RefCell::new(std::env::var_os("RUST_SHOT_DEBUG_TEXT").filter(|p| !p.is_empty()).and_then(|path| {
        match OpenOptions::new().create(true).append(true).open(path) {
            Ok(file) => {
                let mut log = Trace { file: Some(file), start: Some(Instant::now()), ..Default::default() };
                log.line(&format!("START pid={}", std::process::id()));
                Some(log)
            }
            Err(err) => { eprintln!("UI trace: {err}"); None }
        }
    }));
}

impl Trace {
    fn line(&mut self, text: &str) {
        if let (Some(file), Some(start)) = (&mut self.file, self.start) {
            if let Err(err) = writeln!(
                file,
                "+{}ms frame={} {text}",
                start.elapsed().as_millis(),
                self.frame
            ) {
                eprintln!("UI trace: {err}");
                self.file = None;
            }
        }
    }

    fn change(&mut self, text: String) {
        if text != self.previous {
            self.line(&text);
            self.previous = text;
        }
    }

    fn overlay_change(&mut self, visible: bool, region: Option<Region>) -> Option<String> {
        let border = region.filter(|_| visible);
        let state = (visible, border);
        let old = self.border.replace(state);
        if old == Some(state) {
            return None;
        }
        let warning = if old.is_none() && border.is_some() {
            " WARN startup-border"
        } else {
            ""
        };
        Some(format!("overlay={visible} border={border:?}{warning}"))
    }
}

pub(crate) fn with_log(f: impl FnOnce(&mut Trace)) {
    LOG.with_borrow_mut(|slot| {
        if let Some(log) = slot {
            f(log);
        }
    });
}

pub(crate) fn overlay(visible: bool, region: Option<Region>) {
    with_log(|log| {
        if let Some(line) = log.overlay_change(visible, region) {
            log.line(&line);
        }
    });
}

pub(crate) fn hidden() {
    overlay(false, None);
    with_log(|log| log.change("NAV hidden".into()));
}

#[allow(dead_code)]
pub(crate) fn sample(theme: &str, index: usize) {
    with_log(|log| {
        log.previous.clear();
        log.frame = 0;
        log.line(&format!("SAMPLE {theme}/{index:02} overlay=unavailable"));
    });
}

pub(crate) fn icon(icon: Icon, center: Pos2, opacity: f32, alpha: u8) {
    if opacity > 0. && alpha > 0 {
        with_log(|log| {
            if let Some(s) = &mut log.current {
                let _ = write!(s, " {icon:?}@{:.0},{:.0}", center.x, center.y);
            }
        });
    }
}

pub(crate) fn tool(icon: Icon, active: bool, enabled: bool) {
    with_log(|log| {
        if let Some(s) = &mut log.current {
            let _ = write!(s, " [{icon:?} active={active} enabled={enabled}]");
        }
    });
}

pub(crate) fn button(key: &str, response: &Response) {
    with_log(|log| {
        if response.clicked() {
            log.line(&format!("click={key}"));
        }
        if let Some(s) = &mut log.current {
            let _ = write!(
                s,
                " [{key}{}{}{}]",
                if response.hovered() { " hover" } else { "" },
                if response.has_focus() { " focus" } else { "" },
                if response.is_pointer_button_down_on() {
                    " down"
                } else {
                    ""
                }
            );
        }
    });
}

pub(crate) fn finish() {
    with_log(|log| {
        if let Some(text) = log.current.take() {
            log.change(text);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_warn_on_startup_border_and_skip_duplicates() {
        let mut t = Trace::default();
        let r = Some(Region {
            x: 1,
            y: 2,
            w: 30,
            h: 40,
        });
        assert!(t
            .overlay_change(true, r)
            .unwrap()
            .contains("WARN startup-border"));
        assert!(t.overlay_change(true, r).is_none());
        let mut t = Trace::default();
        assert!(t.overlay_change(false, r).unwrap().contains("border=None"));
        assert!(!t.overlay_change(true, r).unwrap().contains("WARN"));
    }
    #[test]
    fn overlay_and_border_are_distinct_startup_signals() {
        let r = Some(Region {
            x: 1,
            y: 2,
            w: 30,
            h: 40,
        });
        let mut t = Trace::default();
        let open = t.overlay_change(true, None).unwrap();
        assert!(open.contains("overlay=true"));
        assert!(open.contains("border=None"));
        assert!(!open.contains("WARN"));
        let picked = t.overlay_change(true, r).unwrap();
        assert!(picked.contains("border=Some"));
        assert!(!picked.contains("WARN"));
        let closed = t.overlay_change(false, None).unwrap();
        assert!(closed.contains("overlay=false"));
        assert!(!closed.contains("WARN"));
    }
}
