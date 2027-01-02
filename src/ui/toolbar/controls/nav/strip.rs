use super::super::super::*;
use super::audio::AudioSpec;
use super::base::ButtonSpec;
use super::model::{mic_tip, scope_icon, scope_tip, NavTone};
use super::Nav;

impl Nav<'_> {
    pub(super) fn selection_strip(&mut self, a: &mut State) -> Option<Command> {
        let t = a.prefs.lang.text();
        let cmd = self.strip_buttons(a, t);
        let mic = a.session_mic.unwrap_or(a.prefs.video.mic);
        let tip = mic_tip(
            t,
            mic,
            !a.mic_missing,
            a.mic_error,
            a.mic_error_reason.as_deref(),
        );
        let mic_x = self.layout.selection_mic_x();
        let clicked = self.audio_toggle(
            a,
            AudioSpec {
                key: "session-mic",
                x: mic_x,
                width: 32.,
                on: mic,
                available: !a.mic_missing,
                error: a.mic_error,
                mic: true,
                tip: &tip,
                alpha: 1.,
                level: a.audio_level_mic,
            },
        );
        if clicked {
            if a.mic_error {
                a.panel(Panel::Audio);
            } else {
                a.session_mic = Some(!mic);
            }
        }
        self.fold(a);
        cmd
    }

    fn strip_buttons(&mut self, a: &mut State, t: &crate::i18n::Text) -> Option<Command> {
        let regions = if a.prefs.video.multi_source {
            a.sources.len().max(1)
        } else {
            1
        };
        let n = options::file_count(
            a.prefs.export.draft.enabled_count(),
            regions,
            a.prefs.sources,
        );
        let files = format!("{n} {}", t.files);
        let outputs_tip = format!("{files} · {} fps", a.source_fps());
        let scope = t.flow_short.to_string();
        let scope_tip = if a.dragging {
            format!("{} · {}", scope_tip(a, t), t.adjusting_area)
        } else {
            scope_tip(a, t)
        };
        let mut cmd = None;
        for (id, x, w, label, tip, tone) in [
            (
                "scope",
                54.,
                92.,
                scope.as_str(),
                scope_tip.as_str(),
                NavTone::Neutral,
            ),
            (
                "outputs",
                155.,
                92.,
                files.as_str(),
                outputs_tip.as_str(),
                NavTone::Neutral,
            ),
            (
                "record",
                331.,
                96.,
                t.flow_record,
                t.record,
                NavTone::Accent,
            ),
            ("cancel", 418., 68., t.cancel, t.cancel, NavTone::Neutral),
        ] {
            if self.strip_button(a, id, x, w, label, tip, tone) {
                match id {
                    "scope" => a.panel(Panel::Scope),
                    "outputs" => {
                        a.panel(Panel::Settings);
                        a.group = 2;
                    }
                    "record" => cmd = Some(Command::Start),
                    _ => {
                        a.session_mic = None;
                        a.session_system = None;
                        a.clear_selection(false);
                        a.selecting = false;
                        a.panel = Panel::None;
                    }
                }
            }
        }
        cmd
    }

    #[allow(clippy::too_many_arguments)]
    fn strip_button(
        &mut self,
        a: &State,
        id: &str,
        x: f32,
        w: f32,
        label: &str,
        tip: &str,
        tone: NavTone,
    ) -> bool {
        let r = self.slot(x, w);
        let adjusting = a.dragging;
        let selected = id == "record"
            || (id == "scope" && (a.panel == Panel::Scope || adjusting))
            || (id == "outputs" && a.panel == Panel::Settings && a.group == 2);
        let hit = self.button(ButtonSpec {
            key: id,
            rect: r,
            bg_rect: r,
            tip,
            enabled: !(id == "record" && adjusting),
            selected,
            loading: id == "scope" && adjusting,
            error: false,
            tone,
            radius: 16,
            alpha: 1.,
        });
        let icon = match id {
            "scope" => Some(scope_icon(a)),
            "outputs" => Some(Icon::Folder),
            "record" => Some(Icon::Video),
            _ => None,
        };
        if id == "scope" && adjusting {
            self.spinner_at(self.at(x - 26.), 16., hit.icon);
        } else if let Some(icon) = icon {
            icon.paint_motion(
                self.ui,
                Id::new(("selected", self.row, id)),
                self.at(x - 26.),
                hit.icon,
                16.,
                hit.hovered,
                hit.clicked,
                0.,
                self.reduce,
            );
        }
        self.text(
            x + if icon.is_some() { 10. } else { 0. },
            label,
            14.,
            hit.fg,
        );
        hit.clicked
    }
}
