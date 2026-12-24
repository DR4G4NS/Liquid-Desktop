fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            // GPUI constructs multiple nested, by-value elements in one frame.
            // Reserve address space for a deep render without raising commit.
            println!("cargo::rustc-link-arg-bin=liquid-desktop=/STACK:4194304");
        }
        println!("cargo:rerun-if-changed=liquid.rc");
        println!("cargo:rerun-if-changed=../../design/liquid.ico");
        embed_resource::compile("liquid.rc", embed_resource::NONE)
            .manifest_required()
            .expect("embed the Liquid application icon");
    }
}
