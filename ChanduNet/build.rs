//! Embeds the icon and version information in the Core executables.
fn main() {
    println!("cargo:rerun-if-changed=assets/icons/icon.ico");
    // Skipped for the dashboard's client-only build, which has its own resources.
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    if env("CARGO_CFG_TARGET_OS") == "windows" && std::env::var_os("CARGO_FEATURE_ENGINE").is_some() {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icons/icon.ico");
        resource.set("ProductName", "ChanduNet");
        resource.compile().expect("resource compilation failed");
    }
}
