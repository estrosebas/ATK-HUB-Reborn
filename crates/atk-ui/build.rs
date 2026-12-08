fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/app.ico");
        res.set("ProductName", "ATK HUB Reborn");
        res.set(
            "FileDescription",
            "Controlador nativo en Rust para periféricos ATK / VXE / VGN",
        );
        res.set("LegalCopyright", "MIT License - ATK HUB Reborn");
        let _ = res.compile();
    }
}
