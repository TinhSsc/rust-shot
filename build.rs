fn main() {
    generate_i18n();
    println!("cargo:rerun-if-changed=packaging/Assets/app.ico");
    #[cfg(target_os = "windows")]
    {
        let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.3.0".into());
        let parts: Vec<u64> = version
            .split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect();
        let get = |i: usize| parts.get(i).copied().unwrap_or(0);
        let version_u64 = (get(0) << 48) | (get(1) << 32) | (get(2) << 16) | get(3);
        winres::WindowsResource::new()
            .set_icon("packaging/Assets/app.ico")
            .set("FileDescription", "Rust Shot")
            .set("ProductName", "Rust Shot")
            .set("OriginalFilename", "rust-shot.exe")
            .set("InternalName", "rust-shot")
            .set("FileVersion", &version)
            .set("ProductVersion", &version)
            .set_version_info(winres::VersionInfo::FILEVERSION, version_u64)
            .set_version_info(winres::VersionInfo::PRODUCTVERSION, version_u64)
            .compile()
            .expect("failed to embed Windows icon and version metadata");
    }
}

fn generate_i18n() {
    use std::{fs, path::Path};
    let dir = Path::new("src/i18n");
    for name in ["fields.txt", "en.txt", "vi.txt"] {
        println!("cargo:rerun-if-changed=src/i18n/{name}");
    }
    let read = |name: &str| -> Vec<String> {
        fs::read_to_string(dir.join(name))
            .unwrap_or_else(|e| panic!("cannot read i18n/{name}: {e}"))
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let fields = read("fields.txt");
    let en = read("en.txt");
    let vi = read("vi.txt");
    fn keys(lines: &[String]) -> Vec<&str> {
        lines
            .iter()
            .map(|l| {
                l.split(':')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_end_matches(',')
            })
            .collect()
    }
    let mut field_keys = keys(&fields);
    let mut en_keys = keys(&en);
    let mut vi_keys = keys(&vi);
    field_keys.sort();
    en_keys.sort();
    vi_keys.sort();
    assert_eq!(field_keys, en_keys, "i18n en.txt does not match fields.txt");
    assert_eq!(field_keys, vi_keys, "i18n vi.txt does not match fields.txt");
    let mut out = String::new();
    out.push_str("#[derive(Clone, Copy)]\npub struct Text {\n");
    for f in &field_keys {
        out.push_str(&format!("    pub {f}: &'static str,\n"));
    }
    out.push_str("}\nimpl Text {\n    #[cfg(test)]\n    pub fn all(&self) -> Vec<&'static str> {\n        vec![\n");
    for f in &field_keys {
        out.push_str(&format!("            self.{f},\n"));
    }
    out.push_str("        ]\n    }\n}\n");
    for (name, lines) in [("EN", &en), ("VI", &vi)] {
        out.push_str(&format!("pub static {name}: Text = Text {{\n"));
        for l in lines {
            out.push_str(&format!("    {l}\n"));
        }
        out.push_str("};\n");
    }
    let out_path = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("i18n_text.rs");
    fs::write(out_path, out).expect("cannot write generated i18n_text.rs");
}
