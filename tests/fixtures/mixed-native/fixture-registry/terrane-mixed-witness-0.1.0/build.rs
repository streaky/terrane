fn main() {
    println!("cargo:rerun-if-changed=build-input.txt");
    let value = std::fs::read_to_string("build-input.txt").unwrap();
    println!("cargo:rustc-env=MIXED_BUILD_VALUE={}", value.trim());
}
