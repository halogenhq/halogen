//! The Media library: the images that writers attach to their articles, which `MediaStore` keeps in the
//! rich editor's folder of the private `local` disk, with no table, and which it lists, finds, renames
//! and deletes through laravel-rust's storage, and the resource at `/admin/media` over it, where the
//! editors keep them.

#[path = "../support/mod.rs"]
mod support;

mod library;
mod store;
