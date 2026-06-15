fn main() {
    // link_app.S is manually generated
    println!("cargo:rerun-if-changed=src/link_app.S");
}
