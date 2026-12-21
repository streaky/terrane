fn main() {
    // Link the object directly: jemalloc provides a weak default, so the linker
    // need not extract our definition from a static archive. Library users
    // must not inherit the server executable's allocator policy.
    println!("cargo::rerun-if-changed=src/allocator.c");
    for object in cc::Build::new()
        .file("src/allocator.c")
        .compile_intermediates()
    {
        println!(
            "cargo::rustc-link-arg-bin=terrane-language-server={}",
            object.display()
        );
    }
}
