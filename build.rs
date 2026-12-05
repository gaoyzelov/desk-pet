fn main() {
    for sheet in [
        "assets/pets/gumbot/sprites.png",
        "assets/pets/mimic/sprites.png",
        "assets/pets/lasttick64/black.png",
    ] {
        let path = std::path::Path::new(sheet);
        if !path.exists() {
            panic!(
                "missing {sheet}: run tools/prepare_assets.ps1 to regenerate the CC0 pet sheets before building"
            );
        }
        println!("cargo:rerun-if-changed={sheet}");
    }

    println!("cargo:rerun-if-changed=assets/icon.ico");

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
