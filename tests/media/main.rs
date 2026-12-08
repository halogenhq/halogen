//! The Media library: the images that writers attach to their posts, which `MediaStore` keeps in
//! the public disk's `media/` folder, with no table, and which it lists, finds, renames and deletes
//! through laravel-rust's storage.

#[path = "../support/mod.rs"]
mod support;

mod store;
