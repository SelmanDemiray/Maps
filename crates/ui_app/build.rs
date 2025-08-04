#[cfg(windows)]
fn main() {
    // Set up Windows application metadata
    let mut res = winres::WindowsResource::new();
    res.set_icon("../../../assets/icon.ico")
        .set("FileDescription", "Kingston Street Visualizer")
        .set("ProductName", "Kingston Street Visualizer")
        .set("CompanyName", "OpenStreetMap Community")
        .set("LegalCopyright", "© 2024 OpenStreetMap Contributors")
        .set("FileVersion", env!("CARGO_PKG_VERSION"))
        .set("ProductVersion", env!("CARGO_PKG_VERSION"))
        // Hide console window - set subsystem to "windows"
        .set_manifest_file("app.manifest");
    
    if let Err(e) = res.compile() {
        eprintln!("Warning: Failed to compile Windows resources: {}", e);
    }
    
    // Tell linker to use Windows subsystem (no console)
    println!("cargo:rustc-link-arg-bins=/SUBSYSTEM:WINDOWS");
}

#[cfg(not(windows))]
fn main() {
    // No build script needed for non-Windows targets
}
