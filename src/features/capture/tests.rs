use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-shot-{tag}-{}",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn formats_and_file_failure() {
    let dir = temp_dir("cap");
    let img = RgbaImage::from_pixel(24, 22, image::Rgba([20, 40, 60, 255]));
    for ext in ["png", "webp", "jpg"] {
        let path = dir.join(format!("shot.{ext}"));
        assert!(save(&img, &path).is_ok());
        assert!(save(&img, &path).is_err());
        assert_eq!(
            image::open(&path).unwrap().to_rgba8().dimensions(),
            img.dimensions()
        );
        assert!(save(&img, &path.join("file.png")).is_err());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn jpeg_flattens_transparency_on_white_and_quality_changes_size() {
    let dir = temp_dir("capq");
    let img = RgbaImage::from_pixel(32, 32, image::Rgba([0, 0, 0, 0]));
    let low = dir.join("low.jpg");
    let high = dir.join("high.jpg");
    save_quality(&img, &low, 30).unwrap();
    save_quality(&img, &high, 95).unwrap();
    let decoded = image::open(&low).unwrap().to_rgb8();
    assert!(decoded.get_pixel(0, 0)[0] >= 250);
    assert!(std::fs::metadata(&high).unwrap().len() >= std::fs::metadata(&low).unwrap().len());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn png_keeps_alpha() {
    let dir = temp_dir("capa");
    let img = RgbaImage::from_pixel(8, 8, image::Rgba([10, 20, 30, 40]));
    let path = dir.join("alpha.png");
    save(&img, &path).unwrap();
    assert_eq!(
        image::open(&path).unwrap().to_rgba8().get_pixel(0, 0)[3],
        40
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn independent_destinations() {
    let img = RgbaImage::from_pixel(24, 22, image::Rgba([20, 40, 60, 255]));
    let path = std::env::temp_dir().join(format!(
        "rust-shot-partial-{}.png",
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let disk = Output::deliver(img.clone(), Some(&path), true, |_| Err("busy".into()));
    assert!(disk.copied.unwrap().is_err());
    assert_eq!(disk.saved.unwrap().unwrap(), path);
    for success in [true, false] {
        let result = Output::deliver(
            img.clone(),
            Some(&path.join("invalid.png")),
            true,
            |pixels| {
                assert_eq!(pixels, &img);
                if success {
                    Ok(())
                } else {
                    Err("busy".into())
                }
            },
        );
        assert_eq!(result.copied.unwrap().is_ok(), success);
        assert!(result.saved.unwrap().is_err());
        assert_eq!(*result.image, img);
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn parallel_delivery_overlaps_copy_and_save_without_cross_failure() {
    let img = RgbaImage::from_pixel(8, 8, image::Rgba([1, 2, 3, 255]));
    let (copy_tx, copy_rx) = std::sync::mpsc::channel();
    let (save_tx, save_rx) = std::sync::mpsc::channel();
    let result = Output::deliver_with_fns(
        img.clone(),
        Some(std::path::Path::new("virtual.png")),
        true,
        move |_| {
            copy_tx.send(()).unwrap();
            save_rx
                .recv_timeout(std::time::Duration::from_secs(2))
                .map_err(|_| "save did not overlap".to_owned())
        },
        move |_, p| {
            save_tx.send(()).unwrap();
            copy_rx
                .recv_timeout(std::time::Duration::from_secs(2))
                .map_err(|_| "copy did not overlap".to_owned())?;
            Ok(p.to_path_buf())
        },
    );
    assert_eq!(result.copied.unwrap(), Ok(()));
    assert_eq!(
        result.saved.unwrap(),
        Ok(std::path::PathBuf::from("virtual.png"))
    );
    assert_eq!(*result.image, img);
}

#[test]
fn parallel_delivery_keeps_success_when_other_destination_fails() {
    let img = RgbaImage::from_pixel(4, 4, image::Rgba([9, 8, 7, 255]));
    let result = Output::deliver_with_fns(
        img,
        Some(std::path::Path::new("virtual.png")),
        true,
        |_| Err("busy".into()),
        |_, p| Ok(p.to_path_buf()),
    );
    assert!(result.copied.unwrap().is_err());
    assert!(result.saved.unwrap().is_ok());
}

#[test]
fn rgba_from_pixels_swaps_bgra_and_forces_opaque_alpha() {
    let image = rgba_from_pixels(&[0xff11_2233, 0x8040_5060], 2, 1);
    assert_eq!(image.get_pixel(0, 0).0, [0x11, 0x22, 0x33, 0xff]);
    assert_eq!(image.get_pixel(1, 0).0, [0x40, 0x50, 0x60, 0xff]);
}
