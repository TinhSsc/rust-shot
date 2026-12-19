fn main() {
    println!("cargo:rerun-if-changed=packaging/Assets/app.ico");
    #[cfg(target_os = "windows")]
    {
        winres::WindowsResource::new()
            .set_icon("packaging/Assets/app.ico")
            .compile()
            .expect("failed to embed Windows icon");
    }
}
