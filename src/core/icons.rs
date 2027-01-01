use eframe::egui::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Warning,
    More,
    Camera,
    Video,
    Maximize,
    Folder,
    Settings,
    Close,
    Reset,
    Play,
    Pause,
    Stop,
    Sliders,
    Keyboard,
    Bell,
    ChevronRight,
    ChevronLeft,
    ChevronDown,
    ChevronUp,
    ArrowLeft,
    Check,
    Window,
    Monitor,
    Monitors,
    Loader,
    Mic,
    MicOff,
    Volume,
    VolumeOff,
    History,
    Download,
    Info,
    BrandYouTube,
    BrandTikTok,
    BrandInstagram,
    BrandFacebook,
    BrandLinkedIn,
    BrandX,
    BrandVimeo,
    BrandTwitch,
    Grid,
    Search,
    Plus,
    Pencil,
    Trash,
    Minus,
    Lock,
}
// Align both texture edges, including odd physical widths at fractional DPI.
fn icon_rect(center: Pos2, px: u32, ppp: f32) -> Rect {
    let size = Vec2::splat(px as f32);
    let min = (center.to_vec2() * ppp - size * 0.5).round();
    Rect::from_min_size((min / ppp).to_pos2(), size / ppp)
}

impl Icon {
    pub(in crate::core) fn svg(self) -> &'static str {
        macro_rules! asset {
            ($file:literal) => {
                include_str!(concat!("../../assets/icons/", $file, ".svg"))
            };
        }
        match self {
            Self::BrandYouTube => asset!("brand-youtube"),
            Self::BrandTikTok => asset!("brand-tiktok"),
            Self::BrandInstagram => asset!("brand-instagram"),
            Self::BrandFacebook => asset!("brand-facebook"),
            Self::BrandLinkedIn => asset!("brand-linkedin"),
            Self::BrandX => asset!("brand-x"),
            Self::BrandVimeo => asset!("brand-vimeo"),
            Self::BrandTwitch => asset!("brand-twitch"),
            Self::Warning => asset!("nav-warning"),
            Self::More => asset!("nav-more"),
            Self::Camera => asset!("nav-cam"),
            Self::Video => asset!("nav-vid"),
            Self::Maximize => asset!("nav-area"),
            Self::Folder => asset!("nav-folder"),
            Self::Settings => asset!("nav-gear"),
            Self::Close => asset!("nav-close"),
            Self::Play => asset!("nav-play"),
            Self::Pause => asset!("nav-pause"),
            Self::Stop => asset!("nav-stop"),
            Self::Reset => asset!("nav-reset"),
            Self::Sliders => asset!("sliders-horizontal"),
            Self::Keyboard => asset!("keyboard"),
            Self::Bell => asset!("bell"),
            Self::ChevronRight => asset!("nav-open"),
            Self::ChevronLeft => asset!("nav-fold"),
            Self::ChevronDown => asset!("nav-down"),
            Self::ChevronUp => asset!("chevron-up"),
            Self::ArrowLeft => asset!("arrow-left"),
            Self::Check => asset!("check"),
            Self::Window => asset!("nav-win"),
            Self::Monitor => asset!("nav-screen"),
            Self::Monitors => asset!("monitors"),
            Self::Loader => asset!("nav-load"),
            Self::Mic => asset!("nav-mic"),
            Self::MicOff => asset!("nav-mic-off"),
            Self::Volume => asset!("volume"),
            Self::VolumeOff => asset!("volume-off"),
            Self::History => asset!("history"),
            Self::Download => asset!("download"),
            Self::Info => asset!("info"),
            Self::Grid => asset!("grid"),
            Self::Search => asset!("search"),
            Self::Plus => asset!("plus"),
            Self::Pencil => asset!("pencil"),
            Self::Trash => asset!("trash"),
            Self::Minus => asset!("minus"),
            Self::Lock => asset!("lock"),
        }
    }
    pub(crate) fn button_image(self, ctx: &Context, size: f32) -> Image<'static> {
        let px = ((size * ctx.pixels_per_point()).round() as u32).max(1);
        let tex = self.texture(ctx, px);
        Image::from_texture((tex.id(), tex.size_vec2())).fit_to_exact_size(Vec2::splat(size))
    }
    fn texture(self, ctx: &Context, px: u32) -> TextureHandle {
        let id = Id::new(("icon", self as u8, px));
        if let Some(handle) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
            return handle;
        }
        let image = raster_at(self, px);
        let opts = TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear));
        let handle = ctx.load_texture("icon", image, opts);
        ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
        handle
    }
    pub fn paint(self, ui: &Ui, center: Pos2, color: Color32, size: f32) {
        #[cfg(debug_assertions)]
        crate::core::trace::icon(self, center, ui.opacity(), color.a());
        let ppp = ui.ctx().pixels_per_point();
        let px = ((size * ppp).round() as u32).max(1);
        let tex = self.texture(ui.ctx(), px);
        Image::new(&tex)
            .tint(color)
            .paint_at(ui, icon_rect(center, px, ppp));
    }
    pub fn paint_rotated(self, ui: &Ui, center: Pos2, color: Color32, size: f32, angle: f32) {
        #[cfg(debug_assertions)]
        crate::core::trace::icon(self, center, ui.opacity(), color.a());
        let ppp = ui.ctx().pixels_per_point();
        let px = ((size * ppp).round() as u32).max(1);
        let tex = self.texture(ui.ctx(), px);
        Image::new(&tex)
            .tint(color)
            .rotate(angle, Vec2::splat(0.5))
            .paint_at(ui, icon_rect(center, px, ppp));
    }
    pub(crate) fn paint_morph(
        ui: &Ui,
        from: Icon,
        to: Icon,
        t: f32,
        center: Pos2,
        color: Color32,
        size: f32,
    ) {
        crate::core::icon_morph::paint(ui, from, to, t, center, color, size);
    }
    pub(crate) fn paint_state(
        self,
        ui: &Ui,
        id: Id,
        center: Pos2,
        color: Color32,
        size: f32,
        instant: bool,
    ) {
        crate::core::icon_morph::paint_state(ui, id, self, center, color, size, instant);
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn paint_motion(
        self,
        ui: &Ui,
        id: Id,
        center: Pos2,
        color: Color32,
        size: f32,
        hovered: bool,
        clicked: bool,
        extra_angle: f32,
        instant: bool,
    ) {
        crate::core::icon_morph::paint_motion(
            ui,
            id,
            self,
            center,
            color,
            size,
            hovered,
            clicked,
            extra_angle,
            instant,
        );
    }
    pub(crate) fn paint_reveal_once(
        self,
        ui: &Ui,
        id: Id,
        center: Pos2,
        color: Color32,
        size: f32,
        instant: bool,
    ) {
        crate::core::icon_morph::paint_reveal_once(ui, id, self, center, color, size, instant);
    }
}
fn raster_at(icon: Icon, px: u32) -> ColorImage {
    use resvg::{tiny_skia, usvg};
    let svg = icon.svg().replace("currentColor", "white");
    let tree = usvg::Tree::from_str(&svg, &Default::default()).expect("embedded SVG");
    let mut pixels = tiny_skia::Pixmap::new(px, px).unwrap();
    let scale = px as f32 / 24.;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixels.as_mut(),
    );
    ColorImage::from_rgba_premultiplied([px as usize, px as usize], pixels.data())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_rect_fractional_dpi_aligns_both_edges() {
        for ppp in [1., 1.25, 1.5, 2.] {
            for px in [15, 16, 21, 24] {
                let r = icon_rect(pos2(17.25, 24.5), px, ppp);
                for edge in [r.min, r.max] {
                    let physical = edge.to_vec2() * ppp;
                    assert!((physical - physical.round()).length() < 0.001);
                }
                assert!((r.width() * ppp - px as f32).abs() < 0.001);
            }
        }
    }

    #[test]
    fn icons_are_visible() {
        use Icon::*;
        for i in [
            Warning,
            More,
            Camera,
            Video,
            Maximize,
            Folder,
            Settings,
            Close,
            Reset,
            Play,
            Pause,
            Stop,
            Sliders,
            Keyboard,
            Bell,
            ChevronRight,
            ChevronLeft,
            ChevronDown,
            ChevronUp,
            ArrowLeft,
            Check,
            Window,
            Monitor,
            Monitors,
            Loader,
            Mic,
            MicOff,
            Volume,
            VolumeOff,
            History,
            Download,
            Info,
            Grid,
            Search,
            Plus,
            Pencil,
            Trash,
            Minus,
            Lock,
        ] {
            for px in [13, 15, 19, 23] {
                assert!(raster_at(i, px).pixels.iter().any(|p| p.a() > 200));
            }
        }
    }
    #[test]
    fn small_icons_have_no_empty_border() {
        let img = raster_at(Icon::Camera, 15);
        assert_eq!(img.size, [15, 15]);
        let lit = img.pixels.iter().filter(|p| p.a() > 0).count();
        assert!(lit > 20, "camera glyph too faint at 15px: {lit}");
    }
}
