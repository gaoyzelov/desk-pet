fn main() {
    let sheet = std::path::Path::new("assets/pets/lasttick64/black.png");
    if !sheet.exists() {
        panic!(
            "missing {}: download the Last Tick cat pack from \
             https://last-tick.itch.io/animated-pixel-cats-64x64 and place the black \
             spritesheet at this path before building",
            sheet.display()
        );
    }
    println!("cargo:rerun-if-changed={}", sheet.display());

    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon.ico");
        resource.set("ProductName", "desk-pet");
        resource.set("FileDescription", "desk-pet");
        if let Err(err) = resource.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}
