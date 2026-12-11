fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    // The posts table of the tests' application, whose old links the plugin keeps.
    println!("cargo::rerun-if-changed=src/tests/migrations");
}
