// build.rs - Embeds the manifest file as a resource during build

fn main() {
    // Embed manifest only on Windows platform
    if cfg!(target_os = "windows") {
        // Compile and embed resource file (.rc)
        let _ = embed_resource::compile("app.rc", embed_resource::NONE);
    }
}
