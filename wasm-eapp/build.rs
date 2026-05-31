fn main() {
    // --- Linker script and memory layout ---
    println!("cargo:rustc-link-arg=-T");
    println!("cargo:rustc-link-arg=./eapp.lds");
    println!("cargo:rustc-link-arg=--defsym");
    println!("cargo:rustc-link-arg=HEAP_SIZE=805306368");
    println!("cargo:rustc-link-arg=--defsym");
    println!("cargo:rustc-link-arg=ECALL_INPUT_SIZE=1024");
    println!("cargo:rustc-link-arg=--defsym");
    println!("cargo:rustc-link-arg=ECALL_OUTPUT_SIZE=2048");

    println!("cargo:rerun-if-changed=src/platform.S");
    cc::Build::new()
        .file("src/platform.S")
        .flag("-march=rv64gc")
        .flag("-mabi=lp64d")
        .compile("platform");
}
