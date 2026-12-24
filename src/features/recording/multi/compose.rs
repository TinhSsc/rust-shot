use crate::core::source::MergeLayout;

/// Compose captured BGRA (`bgr0`) frames of several areas into one canvas
/// matching `source_dimensions` in the export resolver.
pub(super) fn merge_frame(
    out: &mut [u8],
    out_w: usize,
    out_h: usize,
    frames: &[(&[u8], usize, usize)],
    layout: MergeLayout,
) {
    out.fill(0);
    let n = frames.len();
    if n == 0 || out_w == 0 || out_h == 0 {
        return;
    }
    let max_w = frames.iter().map(|f| f.1).max().unwrap_or(1);
    let max_h = frames.iter().map(|f| f.2).max().unwrap_or(1);
    if layout == MergeLayout::Pip {
        if let Some(&(src, fw, fh)) = frames.first() {
            blit_scaled(out, out_w, out_h, src, fw, fh, 0, 0, out_w, out_h);
        }
        let dw = (max_w / 3).max(16);
        let dh = (max_h / 3).max(16);
        for (i, &(src, fw, fh)) in frames.iter().enumerate().skip(1) {
            let off = (i as i32 - 1) * 12;
            let dx = (out_w as i32 - dw as i32 - 12 - off).max(0) as usize;
            let dy = (out_h as i32 - dh as i32 - 12 - off).max(0) as usize;
            blit_scaled(out, out_w, out_h, src, fw, fh, dx, dy, dw, dh);
        }
        return;
    }
    let (cols, rows) = match layout {
        MergeLayout::Horizontal => (n, 1),
        MergeLayout::Vertical => (1, n),
        MergeLayout::Grid | MergeLayout::Pip => {
            let cols = (n as f64).sqrt().ceil().max(1.0) as usize;
            (cols, (n + cols - 1) / cols)
        }
    };
    let _ = rows;
    for (i, &(src, fw, fh)) in frames.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let cell_x = col * max_w;
        let cell_y = row * max_h;
        let dx = cell_x + (max_w - fw) / 2;
        let dy = cell_y + (max_h - fh) / 2;
        blit(out, out_w, out_h, src, fw, fh, dx, dy);
    }
}

fn blit(
    out: &mut [u8],
    ow: usize,
    oh: usize,
    src: &[u8],
    fw: usize,
    fh: usize,
    dx: usize,
    dy: usize,
) {
    if dx >= ow || dy >= oh || fw == 0 || fh == 0 {
        return;
    }
    let w = fw.min(ow - dx);
    let h = fh.min(oh - dy);
    for y in 0..h {
        let so = (y * fw) * 4;
        let doff = ((dy + y) * ow + dx) * 4;
        let len = w * 4;
        if so + len <= src.len() && doff + len <= out.len() {
            out[doff..doff + len].copy_from_slice(&src[so..so + len]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_scaled(
    out: &mut [u8],
    ow: usize,
    oh: usize,
    src: &[u8],
    fw: usize,
    fh: usize,
    dx: usize,
    dy: usize,
    dw: usize,
    dh: usize,
) {
    if fw == 0 || fh == 0 || dw == 0 || dh == 0 || dx >= ow || dy >= oh {
        return;
    }
    let w = dw.min(ow - dx);
    let h = dh.min(oh - dy);
    for y in 0..h {
        let sy = (y * fh / dh).min(fh - 1);
        for x in 0..w {
            let sx = (x * fw / dw).min(fw - 1);
            let so = (sy * fw + sx) * 4;
            let doff = ((dy + y) * ow + dx + x) * 4;
            if so + 4 <= src.len() && doff + 4 <= out.len() {
                out[doff..doff + 4].copy_from_slice(&src[so..so + 4]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: usize, h: usize, v: u8) -> Vec<u8> {
        vec![v; w * h * 4]
    }

    #[test]
    fn merge_frame_grid_places_each_source_in_its_cell() {
        let a = solid(4, 4, 10);
        let b = solid(4, 4, 20);
        let mut out = vec![0u8; 8 * 4 * 4];
        merge_frame(&mut out, 8, 4, &[(&a, 4, 4), (&b, 4, 4)], MergeLayout::Grid);
        assert_eq!(out[(0 * 8 + 0) * 4], 10);
        assert_eq!(out[(0 * 8 + 4) * 4], 20);
        assert_eq!(out[(3 * 8 + 7) * 4], 20);
    }

    #[test]
    fn merge_frame_horizontal_and_vertical_sizes_match_layout() {
        let a = solid(4, 4, 10);
        let b = solid(4, 4, 20);
        let mut h = vec![0u8; 8 * 4 * 4];
        merge_frame(
            &mut h,
            8,
            4,
            &[(&a, 4, 4), (&b, 4, 4)],
            MergeLayout::Horizontal,
        );
        assert_eq!(h[(0 * 8 + 7) * 4], 20);
        let mut v = vec![0u8; 4 * 8 * 4];
        merge_frame(
            &mut v,
            4,
            8,
            &[(&a, 4, 4), (&b, 4, 4)],
            MergeLayout::Vertical,
        );
        assert_eq!(v[(7 * 4) * 4], 20);
    }
}
