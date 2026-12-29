use super::FONT_COUNT;
use eframe::egui::*;

const ACTIVE_FONT: &str = "active-font";
const SYMBOL_FONT: &str = "seguisym.ttf";
const SYMBOL_KEY: &str = "UiSymbol";

pub fn apply_font(ctx: &Context, font: u8) {
    let font = if font < FONT_COUNT { font } else { 0 };
    if ctx.data(|d| d.get_temp::<u8>(Id::new(ACTIVE_FONT))) == Some(font) {
        return;
    }
    install_fonts(ctx, font);
    ctx.data_mut(|d| d.insert_temp(Id::new(ACTIVE_FONT), font));
}

pub(super) fn install(ctx: &Context) {
    install_fonts(ctx, 0);
    ctx.data_mut(|d| d.insert_temp(Id::new(ACTIVE_FONT), 0u8));
}

fn font_files(font: u8) -> (&'static str, &'static str) {
    match font {
        1 => ("arial.ttf", "arialbd.ttf"),
        2 => ("tahoma.ttf", "tahomabd.ttf"),
        3 => ("verdana.ttf", "verdanab.ttf"),
        4 => ("calibri.ttf", "calibrib.ttf"),
        5 => ("georgia.ttf", "georgiab.ttf"),
        _ => ("segoeui.ttf", "seguisb.ttf"),
    }
}

fn load_font(
    fonts: &mut FontDefinitions,
    dir: &Option<std::path::PathBuf>,
    file: &str,
    key: &str,
) -> bool {
    let Some(dir) = dir else { return false };
    let Ok(bytes) = std::fs::read(dir.join(file)) else {
        return false;
    };
    fonts
        .font_data
        .insert(key.into(), FontData::from_owned(bytes).into());
    true
}

fn install_fonts(ctx: &Context, font: u8) {
    let mut fonts = FontDefinitions::default();
    let dir = std::env::var("WINDIR")
        .ok()
        .map(|r| std::path::Path::new(&r).join("Fonts"));
    let (regular, bold) = font_files(if font < FONT_COUNT { font } else { 0 });
    let mut picked = load_font(&mut fonts, &dir, regular, "UiRegular");
    if !picked && font != 0 {
        picked = load_font(&mut fonts, &dir, "segoeui.ttf", "UiRegular");
    }
    if picked {
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "UiRegular".into());
    }
    let mut strong = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let bold_file = if picked && font != 0 {
        bold
    } else {
        "seguisb.ttf"
    };
    if !load_font(&mut fonts, &dir, bold_file, "UiStrong") && font != 0 {
        load_font(&mut fonts, &dir, "seguisb.ttf", "UiStrong");
    }
    if fonts.font_data.contains_key("UiStrong") {
        strong.insert(0, "UiStrong".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("Strong".into()), strong);
    append_symbol_fallback(&mut fonts, &dir);
    ctx.set_fonts(fonts);
}

fn append_symbol_fallback(fonts: &mut FontDefinitions, dir: &Option<std::path::PathBuf>) -> bool {
    if !load_font(fonts, dir, SYMBOL_FONT, SYMBOL_KEY) {
        return false;
    }
    for family in [
        FontFamily::Proportional,
        FontFamily::Monospace,
        FontFamily::Name("Strong".into()),
    ] {
        if let Some(list) = fonts.families.get_mut(&family) {
            if !list.iter().any(|name| name == SYMBOL_KEY) {
                list.push(SYMBOL_KEY.into());
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_fallback_is_last_in_text_families() {
        let mut fonts = FontDefinitions::default();
        let dir = std::env::var("WINDIR")
            .ok()
            .map(|w| std::path::Path::new(&w).join("Fonts"));
        if dir.as_ref().is_some_and(|d| d.join(SYMBOL_FONT).is_file()) {
            assert!(append_symbol_fallback(&mut fonts, &dir));
            for family in [FontFamily::Proportional, FontFamily::Name("Strong".into())] {
                assert_eq!(
                    fonts.families[&family].last().map(String::as_str),
                    Some(SYMBOL_KEY)
                );
            }
        }
    }
}
