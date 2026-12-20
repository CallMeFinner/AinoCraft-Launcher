//! Compile the small C exit-trap shim into the runtime crate.

fn main() {
    println!("cargo:rerun-if-changed=native/exit_shim.c");
    cc::Build::new()
        .file("native/exit_shim.c")
        .compile("ainocraft_exit_shim");
    // dlsym(RTLD_NEXT) in the shim needs libdl on Android/Linux.
    println!("cargo:rustc-link-lib=dl");
}
