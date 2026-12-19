use super::*;
use serde::Deserialize;

const TEMPLATES_JSON: &str = include_str!("../../../docs/multi-export/templates.json");
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TemplateFile {
    templates: Vec<TemplateDef>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TemplateDef {
    name: String,
    #[serde(default)]
    mode: String,
    outputs: Vec<TemplateOutput>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TemplateOutput {
    id: String,
    preset: String,
    #[serde(default)]
    fit: String,
    #[serde(default)]
    anchor: [f32; 2],
    #[serde(default)]
    suffix: String,
    #[serde(default)]
    audio: String,
    #[serde(default)]
    overrides: Overrides,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Overrides {
    width: Option<u32>,
    height: Option<u32>,
    fps: Option<u32>,
    video_kbps: Option<u32>,
    audio_kbps: Option<u32>,
    container: Option<String>,
    codec: Option<String>,
    rate_control: Option<String>,
    gop_frames: Option<serde_json::Value>,
}

fn fit_from(value: &str) -> Fit {
    match value {
        "cover" => Fit::Cover,
        "blur" => Fit::Blur,
        _ => Fit::Contain,
    }
}

fn template_composition(fit: &str, anchor: [f32; 2]) -> Composition {
    let layout = if fit == "cover" {
        FrameLayout::Fill
    } else {
        FrameLayout::Contain
    };
    let background = if fit == "blur" {
        Background::Blur { amount: 12. }
    } else {
        Background::default()
    };
    let ax = anchor[0].clamp(0., 1.);
    let ay = anchor[1].clamp(0., 1.);
    let (layout, offset) = if (ax - 0.5).abs() > 0.01 || (ay - 0.5).abs() > 0.01 {
        let k = if fit == "cover" { 1.0 } else { 0.5 };
        (FrameLayout::Free, [(ax - 0.5) * k, (ay - 0.5) * k])
    } else {
        (layout, [0.0, 0.0])
    };
    let mut c = Composition {
        layout,
        offset,
        zoom: 1.0,
        background,
        snap: true,
    };
    c.sanitize();
    c
}

fn container_from(value: Option<&str>) -> Container {
    match value {
        Some("mkv") => Container::Mkv,
        Some("webm") => Container::Webm,
        _ => Container::Mp4,
    }
}

fn display_name(output_id: &str, preset_id: &str, vi: bool) -> String {
    let platform = preset_id.split('.').next().unwrap_or(preset_id);
    if platform != "custom" {
        return platform_label(platform, vi).to_owned();
    }
    match (output_id, vi) {
        ("square", true) => "Vuông".into(),
        ("square", false) => "Square".into(),
        ("archive", true) => "Lưu trữ".into(),
        ("archive", false) => "Archive".into(),
        ("social", true) => "Mạng xã hội".into(),
        ("social", false) => "Social".into(),
        ("web", _) => "Web".into(),
        ("reels", _) => "Reels".into(),
        ("feed", true) => "Bảng tin".into(),
        ("feed", false) => "Feed".into(),
        ("lesson", true) => "Bài giảng".into(),
        ("lesson", false) => "Lesson".into(),
        ("small", true) => "Bản nhỏ".into(),
        ("small", false) => "Small".into(),
        ("main", _) => "Video".into(),
        (other, _) => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => "Video".into(),
            }
        }
    }
}

pub fn template_label(name: &str, vi: bool) -> &str {
    match name {
        "Một lần quay · Ba tỷ lệ" => {
            if vi {
                "Một lần quay · Ba tỷ lệ"
            } else {
                "One recording · Three ratios"
            }
        }
        "Bài giảng · Chữ rõ" => {
            if vi {
                "Bài giảng · Chữ rõ"
            } else {
                "Lecture · Clear text"
            }
        }
        "Ba định dạng tệp" => {
            if vi {
                "Ba định dạng tệp"
            } else {
                "Three file formats"
            }
        }
        "Dọc và bảng tin" => {
            if vi {
                "Dọc và bảng tin"
            } else {
                "Vertical and feed"
            }
        }
        other => other,
    }
}

pub fn localize_template(set: &ExportSet, vi: bool) -> ExportSet {
    let mut out = set.clone();
    for output in &mut out.outputs {
        output.name = display_name(&output.id, &output.preset, vi);
    }
    out
}

struct TemplateSpec {
    width: u32,
    height: u32,
    fps: u32,
    gop: u32,
    container: Container,
    codec: Codec,
    rate: RateControl,
}

fn template_base(out: &TemplateOutput) -> Preset {
    preset(&out.preset).cloned().unwrap_or(Preset {
        id: out.preset.clone(),
        width: 1920,
        height: 1080,
        fps: 30,
        video_kbps: 8000,
        audio_kbps: 192,
        basis: String::new(),
    })
}

fn template_spec(out: &TemplateOutput, base: &Preset) -> TemplateSpec {
    let width = out.overrides.width.unwrap_or(base.width);
    let height = out.overrides.height.unwrap_or(base.height);
    let fps = out.overrides.fps.unwrap_or(base.fps);
    let gop = out
        .overrides
        .gop_frames
        .as_ref()
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let container = container_from(out.overrides.container.as_deref());
    let codec = match out.overrides.codec.as_deref() {
        Some("vp9") => Codec::Vp9,
        Some("h264") => Codec::H264,
        _ => container.codec(),
    };
    let rate = match out.overrides.rate_control.as_deref() {
        Some("cbr") => RateControl::Cbr,
        Some("crf") => RateControl::Crf(if codec == Codec::Vp9 { 32 } else { 20 }),
        _ => RateControl::Vbr,
    };
    TemplateSpec {
        width,
        height,
        fps,
        gop,
        container,
        codec,
        rate,
    }
}

fn template_output(
    out: &TemplateOutput,
    index: usize,
    base: &Preset,
    spec: TemplateSpec,
    vi: bool,
) -> OutputDraft {
    OutputDraft {
        id: if out.id.is_empty() {
            format!("out{}", index + 1)
        } else {
            out.id.clone()
        },
        enabled: true,
        name: display_name(&out.id, &out.preset, vi),
        preset: out.preset.clone(),
        level: base.level().to_owned(),
        fit: fit_from(&out.fit),
        anchor: [out.anchor[0].clamp(0., 1.), out.anchor[1].clamp(0., 1.)],
        quality: Quality::from_level(base.level()),
        composition: Some(template_composition(&out.fit, out.anchor)),
        follow_source: false,
        width: spec.width,
        height: spec.height,
        ratio: ratio_label(spec.width, spec.height),
        lock_ratio: true,
        fps: spec.fps,
        fps_source: false,
        encode: EncodeDraft {
            container: spec.container,
            codec: spec.codec,
            video_kbps: out.overrides.video_kbps.unwrap_or(base.video_kbps),
            rate: spec.rate,
            gop: spec.gop,
            encoder: Encoder::Auto,
        },
        audio: AudioDraft {
            mode: if out.audio == "off" {
                AudioMode::Off
            } else {
                AudioMode::IfPresent
            },
            kbps: out.overrides.audio_kbps.unwrap_or(base.audio_kbps),
            mono: false,
        },
        file: FileDraft {
            suffix: if out.suffix.is_empty() {
                out.id.clone()
            } else {
                out.suffix.clone()
            },
            ..Default::default()
        },
    }
}

fn template_set(def: &TemplateDef, vi: bool) -> ExportSet {
    let mut set = ExportSet {
        template: def.name.clone(),
        mode: if def.mode == "deferred" {
            RunMode::Deferred
        } else {
            RunMode::Simultaneous
        },
        outputs: Vec::new(),
    };
    for (index, out) in def.outputs.iter().enumerate() {
        let base = template_base(out);
        let spec = template_spec(out, &base);
        set.outputs
            .push(template_output(out, index, &base, spec, vi));
    }
    set
}

pub fn builtin_templates() -> &'static [ExportSet] {
    static SETS: OnceLock<Vec<ExportSet>> = OnceLock::new();
    SETS.get_or_init(|| {
        serde_json::from_str::<TemplateFile>(TEMPLATES_JSON)
            .expect("embedded templates.json is valid")
            .templates
            .iter()
            .map(|def| template_set(def, true))
            .collect()
    })
}

pub fn builtin_templates_localized(vi: bool) -> Vec<ExportSet> {
    builtin_templates()
        .iter()
        .map(|set| localize_template(set, vi))
        .collect()
}

#[allow(dead_code)]
pub fn builtin_template(index: usize) -> Option<ExportSet> {
    builtin_templates().get(index).cloned()
}

pub fn template_by_name(name: &str) -> Option<ExportSet> {
    builtin_templates()
        .iter()
        .find(|s| s.template == name)
        .cloned()
}
