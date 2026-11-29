fn main() {
    println!("cargo:rustc-link-search=native=../build");
    println!("cargo:rustc-link-lib=dylib=notes");
    println!("cargo:rerun-if-changed=../build/libnotes.dylib");
}
