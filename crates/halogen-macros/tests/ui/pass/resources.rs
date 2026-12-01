#[path = "../support/mod.rs"]
mod support;

mod models {
    pub use super::support::User;
}

use halogen::form::{DateTimePicker, Form, Select, TextInput, Textarea, Toggle};
use halogen::table::{Table, TextColumn};
use halogen::Resource;
use laravel::validation::{Rule, Rules};
use support::{Post, PostPolicy, User};

/// `user` defaults to `crate::models::User`.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.schema((
            Select::relationship(Post::user_id, User::name).required(),
            TextInput::make(Post::title).required(),
            Textarea::make(Post::body),
            Toggle::make(Post::published),
            DateTimePicker::make(Post::published_at),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::make(Post::title).searchable().sortable(),))
    }

    fn rules(record: Option<&Post>) -> Rules {
        Rules::new().field("title", [Rule::not_one_of(record.map(|post| post.title.clone()))])
    }
}

/// A form without fields, and every label given.
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    user = support::User,
    slug = "articles",
    model_label = "article",
    plural_model_label = "articles",
    navigation_label = "Writing",
    navigation_icon = "newspaper",
    record_title_attribute = "title",
)]
impl ArticleResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

/// A column the macro can't see, which the resource couldn't save.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl IndirectResource {
    fn form(form: Form<Post>) -> Form<Post> {
        let title = Post::title;
        form.schema((TextInput::make(title),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let panic = std::panic::catch_unwind(IndirectResource::new).err().expect("`new` panics");
    assert_eq!(
        panic.downcast_ref::<String>().map(String::as_str),
        Some("IndirectResource can't save the form field `title`: write its column as `Post::title` in `form()`")
    );
    let _ = std::panic::take_hook();

    let posts = PostResource::new();
    let schema = Resource::<User>::schema(&posts);
    assert_eq!(
        (schema.slug.as_str(), schema.model_label.as_str(), schema.navigation_label.as_str()),
        ("posts", "post", "Posts")
    );
    assert_eq!(schema.record_route_key_name, "id");

    let articles = ArticleResource::default();
    let schema = Resource::<User>::schema(&articles);
    assert_eq!(Resource::<User>::slug(&articles), "articles");
    assert_eq!(schema.navigation_label, "Writing");
    assert_eq!(schema.navigation_icon.as_deref(), Some("newspaper"));
    assert_eq!(schema.record_title_attribute.as_deref(), Some("title"));
}
