//! The row structs that `#[halogen::resource]` generates for its pages (D11).

#[path = "ui/support/mod.rs"]
mod support;

mod models {
    pub use super::support::User;
}

use halogen::form::{Form, Placeholder, Select, TextInput, Textarea};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use serde_json::{Value, json};
use support::{Category, CategoryPolicy, Post, PostPolicy, User, UserPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = "title")]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Select::relationship(Post::user_id, User::name).required(),
            TextInput::new(Post::title).required(),
            Textarea::new(Post::body),
            Placeholder::new("created_at"),
            Placeholder::new("notice").content("Shown as it is."),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::published_at).date_time(),))
            .filters((
                TernaryFilter::new(Post::published),
                SelectFilter::relationship(Post::user_id, User::name),
            ))
    }
}

#[halogen::resource(model = User, policy = UserPolicy)]
impl UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required(),
            TextInput::new(User::password).password().required(),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }
}

/// Found by its slug, which the form shows too.
#[halogen::resource(model = Category, policy = CategoryPolicy)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

#[halogen::resource(model = Post, policy = PostPolicy)]
impl IndirectColumnResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        let published = Post::published;
        table.columns((IconColumn::new(published).boolean(),))
    }
}

const CREATED_AT: &str = "created_at";

/// Whether the list shows each post's body, which it doesn't.
const SHOWS_BODY: bool = false;

#[halogen::resource(model = Post, policy = PostPolicy)]
impl ConditionalColumnResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        let table = table.columns((TextColumn::new(Post::title),));
        if SHOWS_BODY {
            table.columns((TextColumn::new(Post::body),))
        } else {
            table
        }
    }
}

#[halogen::resource(model = Post, policy = PostPolicy)]
impl IndirectPlaceholderResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((Placeholder::new(CREATED_AT),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

/// A post as its model serializes it.
fn post() -> Value {
    json!({
        "id": 1,
        "user_id": 2,
        "title": "Hello",
        "body": "Long text",
        "published": false,
        "published_at": null,
        "created_at": "2026-12-02T10:00:00Z",
        "updated_at": "2026-12-02T11:00:00Z",
    })
}

/// The keys of a serialized row, sorted.
fn keys(row: Value) -> Vec<String> {
    let mut keys: Vec<String> = row.as_object().expect("a row is an object").keys().cloned().collect();
    keys.sort();
    keys
}

/// Every attribute of a record: a list that would let any field through.
fn every_attribute(record: &Value) -> Vec<String> {
    record
        .as_object()
        .expect("a record is an object")
        .keys()
        .cloned()
        .collect()
}

#[test]
fn a_list_row_has_exactly_the_route_key_the_title_and_the_shown_columns() {
    let posts = PostResource::new();
    let row = serde_json::to_value(PostIndexRow::new(post(), &posts.index_attributes)).unwrap();
    assert_eq!(row, json!({ "id": 1, "title": "Hello", "published_at": null }));

    // The struct has no field for any other attribute, whatever the page asks for.
    let row = serde_json::to_value(PostIndexRow::new(post(), &every_attribute(&post()))).unwrap();
    assert_eq!(row, json!({ "id": 1, "title": "Hello", "published_at": null }));
}

#[test]
fn a_list_row_leaves_out_a_column_that_the_built_table_does_not_show() {
    let posts = ConditionalColumnResource::new();
    let row = serde_json::to_value(ConditionalColumnIndexRow::new(post(), &posts.index_attributes)).unwrap();
    assert_eq!(row, json!({ "id": 1, "title": "Hello" }));
}

#[test]
fn an_edit_record_has_exactly_the_attributes_that_the_form_shows() {
    let posts = PostResource::new();
    let record = serde_json::to_value(PostEditRecord::new(post(), &posts.edit_attributes)).unwrap();
    assert_eq!(keys(record), ["body", "created_at", "id", "title", "user_id"]);

    // The struct has no field for any other attribute, whatever the page asks for.
    let record = serde_json::to_value(PostEditRecord::new(post(), &every_attribute(&post()))).unwrap();
    assert_eq!(keys(record), ["body", "created_at", "id", "title", "user_id"]);
}

#[test]
fn an_edit_record_has_no_password() {
    let users = UserResource::new();
    let user = json!({ "id": 1, "name": "Ann", "password": "$2y$12$hash" });
    let record = serde_json::to_value(UserEditRecord::new(user.clone(), &users.edit_attributes)).unwrap();
    assert_eq!(record, json!({ "id": 1, "name": "Ann" }));
    let row = serde_json::to_value(UserIndexRow::new(user, &users.index_attributes)).unwrap();
    assert_eq!(row, json!({ "id": 1, "name": "Ann" }));
}

#[test]
fn a_row_has_the_model_route_key() {
    let categories = CategoryResource::new();
    let category = json!({ "id": 7, "name": "News", "slug": "news", "status": "draft" });
    let row = serde_json::to_value(CategoryIndexRow::new(category.clone(), &categories.index_attributes)).unwrap();
    assert_eq!(row, json!({ "slug": "news", "name": "News" }));
    let record = serde_json::to_value(CategoryEditRecord::new(category, &categories.edit_attributes)).unwrap();
    assert_eq!(record, json!({ "slug": "news", "name": "News" }));
}

#[test]
fn a_row_leaves_out_what_the_model_does_not_serialize() {
    let posts = PostResource::new();
    let row = serde_json::to_value(PostIndexRow::new(json!({ "id": 1 }), &posts.index_attributes)).unwrap();
    assert_eq!(row, json!({ "id": 1 }));
}

#[test]
#[should_panic(
    expected = "IndirectColumnResource can't show `published` on the list page: write its column as `Post::published` \
                in `table()`"
)]
fn a_shown_column_must_be_written_as_a_column_of_the_model() {
    IndirectColumnResource::new();
}

#[test]
#[should_panic(
    expected = "IndirectPlaceholderResource can't show `created_at` on the edit page: write its column as \
                `Post::created_at`, or a placeholder's name as a string literal, in `form()`"
)]
fn a_placeholder_name_must_be_a_string_literal() {
    IndirectPlaceholderResource::new();
}
