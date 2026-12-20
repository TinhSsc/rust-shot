use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

/// Stable AppUserModelID for portable builds. Packaged (MSIX) builds keep the
/// identity Windows assigns from the package manifest.
pub const PORTABLE_AUMID: &str = "TinhSsc.RustShot";

pub fn app_user_model_id(packaged: bool) -> Option<&'static str> {
    if packaged {
        None
    } else {
        Some(PORTABLE_AUMID)
    }
}

/// Applies the explicit AUMID for portable builds; packaged builds are left to
/// the package identity. Returns whether an explicit id was applied.
pub fn apply_aumid(packaged: bool) -> bool {
    let Some(id) = app_user_model_id(packaged) else {
        return false;
    };
    let wide: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    unsafe { SetCurrentProcessExplicitAppUserModelID(wide.as_ptr()) >= 0 }
}

/// Renders the brand logo SVG into RGBA pixels for the window icon.
pub fn icon_rgba(px: u32) -> Vec<u8> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(
        include_str!("../../assets/rust-shot-v2.svg"),
        &Default::default(),
    )
    .expect("brand logo SVG");
    let size = tree.size();
    let scale = px as f32 / size.width();
    let mut pixmap = tiny_skia::Pixmap::new(px, px).expect("logo pixmap");
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, px as f32 / size.height()),
        &mut pixmap.as_mut(),
    );
    let mut rgba = pixmap.data().to_vec();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let a = pixel[3] as u16;
        if a == 0 || a == 255 {
            continue;
        }
        for channel in &mut pixel[..3] {
            *channel = (*channel as u16 * 255 / a).min(255) as u8;
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_uses_stable_aumid_and_packaged_keeps_package_identity() {
        assert_eq!(app_user_model_id(false), Some("TinhSsc.RustShot"));
        assert_eq!(app_user_model_id(true), None);
    }

    #[test]
    fn window_icon_renders_the_brand_logo_at_requested_size() {
        let rgba = icon_rgba(32);
        assert_eq!(rgba.len(), 32 * 32 * 4);
        let opaque = rgba.chunks_exact(4).filter(|p| p[3] > 200).count();
        assert!(opaque > 700, "logo icon is cropped: {opaque} opaque pixels");
    }
}
