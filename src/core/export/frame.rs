use super::*;
use crate::Region;

pub const MIN_SIDE: u32 = 2;

pub fn even_up(value: u32) -> u32 {
    ((value.max(1) + 1) & !1).max(MIN_SIDE)
}

pub fn even_down(value: u32) -> u32 {
    (value.max(MIN_SIDE) & !1).max(MIN_SIDE)
}

pub fn expand_region(r: Region) -> Region {
    Region {
        w: even_up(r.w.max(1) as u32) as i32,
        h: even_up(r.h.max(1) as u32) as i32,
        ..r
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameSize {
    Known { width: u32, height: u32 },
    Pending,
}

impl FrameSize {
    pub fn known(self) -> Option<(u32, u32)> {
        match self {
            Self::Known { width, height } => Some((width, height)),
            Self::Pending => None,
        }
    }
}

pub fn ratio_parts(ratio: &str) -> Option<(u64, u64)> {
    let s = ratio.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("source") || s.eq_ignore_ascii_case("custom") {
        return None;
    }
    let (a, b) = s.split_once(':')?;
    let rw: u64 = a.trim().parse().ok()?;
    let rh: u64 = b.trim().parse().ok()?;
    (rw > 0 && rh > 0).then_some((rw, rh))
}

fn fit_ratio(source_w: u32, source_h: u32, rw: u64, rh: u64) -> (u32, u32) {
    let sw = even_up(source_w) as u64;
    let sh = even_up(source_h) as u64;
    let target = rw as f64 / rh as f64;
    let src = sw as f64 / sh as f64;
    if src >= target {
        let w = ((sh * rw) / rh).max(MIN_SIDE as u64) as u32;
        (even_down(w.min(sw as u32)), sh as u32)
    } else {
        let h = ((sw * rh) / rw).max(MIN_SIDE as u64) as u32;
        (sw as u32, even_down(h.min(sh as u32)))
    }
}

/// Single source of truth for the output frame: follows the captured source and
/// chosen ratio, never enlarges by default, and reports Pending when the source
/// is not known yet.
pub fn output_size(out: &OutputDraft, source: Option<(u32, u32)>) -> FrameSize {
    if out.follow_source {
        let Some((sw, sh)) = source else {
            return FrameSize::Pending;
        };
        let sw = even_up(sw);
        let sh = even_up(sh);
        match ratio_parts(&out.ratio) {
            Some((rw, rh)) => {
                let (width, height) = fit_ratio(sw, sh, rw, rh);
                FrameSize::Known { width, height }
            }
            None => FrameSize::Known {
                width: sw,
                height: sh,
            },
        }
    } else {
        FrameSize::Known {
            width: validate::round_even(out.width.max(MIN_SIDE)),
            height: validate::round_even(out.height.max(MIN_SIDE)),
        }
    }
}

pub fn output_ratio(out: &OutputDraft) -> String {
    if out.follow_source {
        if ratio_parts(&out.ratio).is_some() {
            out.ratio.clone()
        } else {
            "source".into()
        }
    } else if !out.ratio.is_empty() && out.ratio != "custom" {
        out.ratio.clone()
    } else {
        catalog::ratio_label(out.width, out.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(ratio: &str) -> OutputDraft {
        OutputDraft {
            follow_source: true,
            ratio: ratio.into(),
            ..Default::default()
        }
    }

    #[test]
    fn source_frame_stays_unchanged_and_even() {
        assert_eq!(
            output_size(&draft("source"), Some((1921, 1081))),
            FrameSize::Known {
                width: 1922,
                height: 1082
            }
        );
        assert_eq!(output_size(&draft("source"), None), FrameSize::Pending);
    }

    #[test]
    fn ratio_frame_fits_inside_source_without_upscaling() {
        assert_eq!(
            output_size(&draft("9:16"), Some((1920, 1080))),
            FrameSize::Known {
                width: 606,
                height: 1080
            }
        );
        assert_eq!(
            output_size(&draft("16:9"), Some((1000, 800))),
            FrameSize::Known {
                width: 1000,
                height: 562
            }
        );
        assert_eq!(
            output_size(&draft("1:1"), Some((1080, 1920))),
            FrameSize::Known {
                width: 1080,
                height: 1080
            }
        );
    }

    #[test]
    fn explicit_frame_rounds_even_up() {
        let out = OutputDraft {
            follow_source: false,
            width: 1079,
            height: 1921,
            ..Default::default()
        };
        assert_eq!(
            output_size(&out, None),
            FrameSize::Known {
                width: 1080,
                height: 1922
            }
        );
    }
}
