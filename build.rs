fn main() {
    println!("cargo:rerun-if-changed=assets/sprites.png");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon.ico");
        resource.set("ProductName", "DeskPet");
        resource.set("FileDescription", "DeskPet");
        resource.set("CompanyName", "gaozelov");
        resource.set("InternalName", "DeskPet");
        resource.set("Comments", "A quirky animated desktop pet for Windows");
        resource.set("LegalCopyright", "Copyright (c) 2026 gaozelov");
        resource.set("OriginalFilename", "DeskPet.exe");
        if let Err(err) = resource.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}
