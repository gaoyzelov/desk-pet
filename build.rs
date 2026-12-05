fn main() {
    for sheet in [
        "assets/pets/gumbot/sprites.png",
        "assets/pets/mimic/sprites.png",
        "assets/pets/lasttick64/sprites.png",
    ] {
        let path = std::path::Path::new(sheet);
        if !path.exists() {
            panic!(
                "missing {sheet}: restore the asset from the repository, or run tools/prepare_assets.ps1 for the Gum Bot/Mimic sheets"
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
        resource.set("CompanyName", "gaozelov");
        resource.set("InternalName", "desk-pet");
        resource.set("Comments", "A quirky animated desktop pet for Windows");
        resource.set("LegalCopyright", "Copyright (c) 2026 gaozelov");
        resource.set("OriginalFilename", "desk-pet.exe");
        if let Err(err) = resource.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}
