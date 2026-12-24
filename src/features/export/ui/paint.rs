use super::*;

pub(crate) fn source_texture(ui: &Ui, a: &Ctx) -> (TextureHandle, (u32, u32)) {
    if let Some(img) = a.export.source.as_ref() {
        let key = a.export.source_key.clone().unwrap_or_default();
        let id = Id::new(("export-src", key));
        if let Some(t) = ui.data(|d| d.get_temp::<TextureHandle>(id)) {
            return (t, (img.width().max(1), img.height().max(1)));
        }
        let tex = ui.ctx().load_texture(
            "export-src",
            ColorImage::from_rgba_unmultiplied(
                [img.width() as usize, img.height() as usize],
                img.as_raw(),
            ),
            TextureOptions::LINEAR,
        );
        ui.data_mut(|d| d.insert_temp(id, tex.clone()));
        return (tex, (img.width().max(1), img.height().max(1)));
    }
    let id = Id::new("export-src-sample");
    if let Some(t) = ui.data(|d| d.get_temp::<TextureHandle>(id)) {
        return (t, (480, 270));
    }
    let img = sample_scene(480, 270);
    let tex = ui.ctx().load_texture(
        "export-src-sample",
        ColorImage::from_rgba_unmultiplied([480, 270], img.as_raw()),
        TextureOptions::LINEAR,
    );
    ui.data_mut(|d| d.insert_temp(id, tex.clone()));
    (tex, (480, 270))
}

pub(crate) fn bg_texture(ui: &Ui, path: &std::path::Path) -> Option<TextureHandle> {
    let id = Id::new(("export-bg", path.display().to_string()));
    if let Some(t) = ui.data(|d| d.get_temp::<Option<TextureHandle>>(id)) {
        return t;
    }
    let tex = image::open(path).ok().map(|img| {
        let img = img.to_rgba8();
        ui.ctx().load_texture(
            "export-bg",
            ColorImage::from_rgba_unmultiplied(
                [img.width() as usize, img.height() as usize],
                img.as_raw(),
            ),
            TextureOptions::LINEAR,
        )
    });
    ui.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

pub(crate) fn thumbnail(ui: &Ui, a: &Ctx, index: usize, rect: Rect) {
    let (tex, size) = source_texture(ui, a);
    let (ow, oh) = output_frame(a, index).known().unwrap_or((1920, 1080));
    let comp = a.prefs.export.draft.outputs[index].comp();
    let rect = editor::canvas_rect(rect, (ow, oh));
    let bg = match &comp.background {
        Background::Image { path } => bg_texture(ui, path),
        _ => None,
    };
    let painter = ui.painter().with_clip_rect(rect);
    paint_composition(
        &painter,
        rect,
        &tex,
        size,
        (ow, oh),
        &comp,
        bg.as_ref(),
        false,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_composition(
    painter: &Painter,
    rect: Rect,
    tex: &TextureHandle,
    src_size: (u32, u32),
    output: (u32, u32),
    comp: &Composition,
    bg_tex: Option<&TextureHandle>,
    ghost: bool,
) {
    let canvas = (rect.width().max(2.) as u32, rect.height().max(2.) as u32);
    let g = compose::compute(src_size, canvas, comp);
    paint_background(painter, rect, tex, src_size, comp, bg_tex);
    let uv = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
    let draw = Rect::from_min_size(
        rect.min + vec2(g.x as f32, g.y as f32),
        vec2(g.draw_w as f32, g.draw_h as f32),
    );
    let tint = if ghost {
        theme::ghost_tint()
    } else {
        theme::IMAGE_TINT
    };
    painter.image(tex.id(), draw, uv, tint);
    let _ = output;
}

fn paint_background(
    painter: &Painter,
    rect: Rect,
    tex: &TextureHandle,
    src_size: (u32, u32),
    comp: &Composition,
    bg_tex: Option<&TextureHandle>,
) {
    let uv = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
    match &comp.background {
        Background::Solid { color } => {
            painter.rect_filled(rect, 0, theme::custom_rgb(*color));
        }
        Background::Gradient { a, b } => {
            let ca = theme::custom_rgb(*a);
            let cb = theme::custom_rgb(*b);
            let mut mesh = Mesh::default();
            let denom = (rect.width() + rect.height()).max(1.);
            let mut corner = |p: Pos2| {
                let t = ((p.x - rect.left()) + (p.y - rect.top())) / denom;
                mesh.colored_vertex(p, theme::mix_rgb(ca, cb, t));
            };
            corner(rect.left_top());
            corner(rect.right_top());
            corner(rect.right_bottom());
            corner(rect.left_bottom());
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            painter.add(mesh);
        }
        Background::Blur { .. } => {
            let cover = cover_rect(src_size, rect);
            painter.image(tex.id(), cover, uv, theme::image_tint(180));
        }
        Background::Image { .. } => match bg_tex {
            Some(t) => {
                let (w, h) = (
                    t.size_vec2().x.max(1.) as u32,
                    t.size_vec2().y.max(1.) as u32,
                );
                let cover = cover_rect((w, h), rect);
                painter.image(t.id(), cover, uv, theme::image_tint(255));
            }
            None => {
                painter.rect_filled(rect, 0, theme::custom_rgb([0, 0, 0]));
            }
        },
        Background::Transparent => paint_checker(painter, rect),
    }
}

fn paint_checker(painter: &Painter, rect: Rect) {
    let (a1, a2) = theme::checker(painter.ctx().style().visuals.dark_mode);
    let cell = 9.;
    painter.rect_filled(rect, 0, a1);
    let mut y = rect.top();
    let mut row = 0;
    while y < rect.bottom() {
        let mut x = rect.left() + if row % 2 == 0 { cell } else { 0. };
        while x < rect.right() {
            let cell_rect = Rect::from_min_size(pos2(x, y), vec2(cell, cell)).intersect(rect);
            painter.rect_filled(cell_rect, 0, a2);
            x += 2. * cell;
        }
        y += cell;
        row += 1;
    }
}

pub(crate) fn cover_rect(size: (u32, u32), target: Rect) -> Rect {
    let (sw, sh) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let scale = (target.width() / sw).max(target.height() / sh);
    let w = sw * scale;
    let h = sh * scale;
    Rect::from_center_size(target.center(), vec2(w, h))
}

pub(crate) fn sample_scene(w: u32, h: u32) -> image::RgbaImage {
    use image::{Rgba, RgbaImage};
    let sky_top = [102, 162, 220];
    let sky_bot = [255, 227, 170];
    let mut img = RgbaImage::new(w, h);
    let horizon = (h as f32 * 0.55) as u32;
    for y in 0..h {
        for x in 0..w {
            let px = if y < horizon {
                let t = y as f32 / horizon.max(1) as f32;
                let m =
                    |i: usize| (sky_top[i] as f32 * (1. - t) + sky_bot[i] as f32 * t).round() as u8;
                Rgba([m(0), m(1), m(2), 255])
            } else {
                let t = (y - horizon) as f32 / (h - horizon).max(1) as f32;
                let m = |a: u8, b: u8| (a as f32 * (1. - t) + b as f32 * t).round() as u8;
                Rgba([m(88, 15), m(174, 43), m(194, 71), 255])
            };
            img.put_pixel(x, y, px);
        }
    }
    let (cx, cy, r) = (w as f32 * 0.62, h as f32 * 0.28, h as f32 * 0.11);
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d < r {
                img.put_pixel(x, y, Rgba([255, 246, 206, 255]));
            }
        }
    }
    let band = (h as f32 * 0.42) as u32;
    for x in 0..w {
        let climb = ((x as f32 * 0.03).sin() + 1.0) * 0.5;
        let top = band - (climb * h as f32 * 0.14) as u32;
        for y in top..horizon {
            img.put_pixel(x, y, Rgba([40, 62, 101, 255]));
        }
    }
    img
}
