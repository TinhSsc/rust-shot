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
