// Rebuild when the embedded catalog or templates change (include_dir does not track new files).
fn main() {
    println!("cargo:rerun-if-changed=../../catalog");
    println!("cargo:rerun-if-changed=../../templates");
}
