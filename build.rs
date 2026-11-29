fn main() {
    println!("cargo:rustc-link-search=native=/home/max/Documents/projects/local/machin-lab/batik/lib");
    println!("cargo:rustc-link-lib=dylib=pakem");
    println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
}
