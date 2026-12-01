//! Hand-expanded output of `#[halogen::resource]` for two resources whose `form()` is:
//!
//! ```ignore
//! form.schema([
//!     TextInput::make(Post::title),
//!     Textarea::make(Post::body),
//!     Toggle::make(Post::published),
//!     DateTimePicker::make(Post::published_at),
//! ])
//!
//! form.schema([
//!     TextInput::make(User::name),
//!     TextInput::make(User::email),
//!     TextInput::make(User::password).password(),
//! ])
//! ```
//!
//! The macro copies each `Model::field` path into a `take` call and names the setter after the
//! path's last segment. Everything here is public API: `Model::create()`, `model.update()`, the
//! per-column setters they generate, and `Column::name`.

use halogen_s4::{FormInput, FormValue};
use laravel::model::Column;
use serde_json::{Map, Value};

use crate::models::{Post, User};

/// Infers the column's type `T` from `Column<M, T>` and decodes the field's input for it.
fn take<M, T: FormValue>(form: &mut FormInput, column: Column<M, T>) -> Option<T::Input> {
    form.take::<T>(column.name())
}

pub struct PostResource;

impl PostResource {
    /// `writable` are the fields that the built form lets a create write.
    pub async fn store(input: Map<String, Value>, writable: &[&str]) -> laravel::Result<Post> {
        let mut form = FormInput::new(input, writable);
        let mut create = Post::create();
        if let Some(value) = take(&mut form, Post::title) {
            create = create.title(value);
        }
        if let Some(value) = take(&mut form, Post::body) {
            create = create.body(value);
        }
        if let Some(value) = take(&mut form, Post::published) {
            create = create.published(value);
        }
        if let Some(value) = take(&mut form, Post::published_at) {
            create = create.published_at(value);
        }
        form.finish()?;

        create.await
    }

    pub async fn update(post: &mut Post, input: Map<String, Value>, writable: &[&str]) -> laravel::Result<()> {
        let mut form = FormInput::new(input, writable);
        let mut update = post.update();
        if let Some(value) = take(&mut form, Post::title) {
            update = update.title(value);
        }
        if let Some(value) = take(&mut form, Post::body) {
            update = update.body(value);
        }
        if let Some(value) = take(&mut form, Post::published) {
            update = update.published(value);
        }
        if let Some(value) = take(&mut form, Post::published_at) {
            update = update.published_at(value);
        }
        form.finish()?;

        update.await
    }
}

pub struct UserResource;

impl UserResource {
    pub async fn store(input: Map<String, Value>, writable: &[&str]) -> laravel::Result<User> {
        let mut form = FormInput::new(input, writable);
        let mut create = User::create();
        if let Some(value) = take(&mut form, User::name) {
            create = create.name(value);
        }
        if let Some(value) = take(&mut form, User::email) {
            create = create.email(value);
        }
        if let Some(value) = take(&mut form, User::password) {
            create = create.password(value);
        }
        form.finish()?;

        create.await
    }
}

/// The bridge that lets `halogen` builders accept `Post::title` while `halogen` can't name
/// `Column`. One impl per model, so it can't come from `#[halogen::resource]` if two resources
/// share a model; a P1 question, not needed by the write path above.
impl<T: 'static> halogen_s4::ModelColumn<Post> for Column<Post, T> {
    type Value = T;

    fn name(&self) -> &'static str {
        Column::name(self)
    }
}

pub fn title_input() -> halogen_s4::TextInput {
    halogen_s4::TextInput::make(Post::title)
}
