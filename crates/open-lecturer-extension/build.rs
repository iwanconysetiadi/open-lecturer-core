fn main() {
    let skills = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../open-lecturer-app/assets/builtin-skills");
    println!("cargo:rerun-if-changed={}", skills.display());
}
