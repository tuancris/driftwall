//! Embeds the app icon and version info into the Windows .exe.
//! Does nothing when building for macOS.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon/driftwall.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/icon/driftwall.ico")
        .set("ProductName", "Driftwall")
        .set("FileDescription", "Driftwall live wallpapers");
    // Not fatal: cross-checking from macOS has no resource compiler.
    if let Err(e) = res.compile() {
        println!("cargo:warning=could not embed Windows resources: {e}");
    }
}
