fn main() {
    // Cargo must rebuild embedded presets when an avatar, rule, or manifest changes.
    let assets =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../open-lecturer-app/assets/builtin-assistants");
    println!("cargo:rerun-if-changed={}", assets.display());
}
