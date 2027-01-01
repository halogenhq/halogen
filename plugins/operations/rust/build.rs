// `laravel::db::migrations!` reads `database/migrations` as the crate compiles, so Cargo compiles it again when a
// migration there is added, changed or renamed.
fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
