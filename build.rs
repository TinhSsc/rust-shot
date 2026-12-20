fn main() {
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
