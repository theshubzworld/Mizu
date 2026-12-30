//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/mizu.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Mizu")
        .set("FileDescription", "Mizu — Liquid-Glass Dock & Living Desktop")
        .set("CompanyName", "Shubz World")
        .set("OriginalFilename", "mizu.exe")
        .set("InternalName", "mizu")
        .set("LegalCopyright", "Shubz World (based on Smooth, GPL-3.0)");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
