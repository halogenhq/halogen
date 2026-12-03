#[path = "../support/mod.rs"]
mod support;

mod models {
    pub use super::support::User;
}

use halogen::action::Actions;
use halogen::form::{DateTimePicker, Form, Select, TextInput, Textarea, Toggle};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Resource};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::validation::{Rule, Rules};
use support::{Category, CategoryPolicy, Post, PostPolicy, User, UserPolicy};

/// `user` defaults to `crate::models::User`.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Select::relationship(Post::user_id, User::name).required(),
            TextInput::new(Post::title).required(),
            Textarea::new(Post::body),
            Toggle::new(Post::published),
            DateTimePicker::new(Post::published_at),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).searchable().sortable(),))
    }

    fn rules(user: &User, record: Option<&Post>) -> Rules {
        Rules::new()
            .field("title", [Rule::not_one_of(record.map(|post| post.title.clone()))])
            .field("user_id", [Rule::one_of([user.id.to_string()])])
    }
}

/// A model found by its slug, with unique text columns, and fields that a create may leave out
/// because their columns are `#[default]` or a timestamp.
#[halogen::resource(model = Category, policy = CategoryPolicy)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().unique(),
            TextInput::new(Category::slug).required().unique(),
            TextInput::new(Category::status),
            DateTimePicker::new(Category::created_at),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
    }
}

/// `Rule::unique` can't look up a password hash.
#[halogen::resource(model = User, policy = UserPolicy)]
impl UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required(),
            TextInput::new(User::password).password().required().unique(),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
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
    navigation_icon = Icon::Newspaper,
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

/// Whole records for the pages, and a relationship that only a filter has.
#[halogen::resource(model = Post, policy = PostPolicy, without_projection)]
impl WholePostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title),))
            .filters((SelectFilter::relationship(Post::user, User::name),))
    }
}

/// A query scope, the policy's own `view`, the write hooks, `async` or not, and writes outside
/// the panel's transactions.
#[halogen::resource(model = Post, policy = PostPolicy, view = true, database_transactions = false)]
impl ScopedResource {
    fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    async fn before_create(_user: &User) -> laravel::Result<()> {
        Ok(())
    }

    fn after_create(_post: &Post, _user: &User) -> laravel::Result<()> {
        Ok(())
    }

    fn before_save(post: &Post, _user: &User) -> laravel::Result<()> {
        laravel::abort_if(post.published, 409)
    }

    async fn after_save(_post: &Post, _user: &User) -> laravel::Result<()> {
        Ok(())
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

/// Saves that no version check guards.
#[halogen::resource(model = Post, policy = PostPolicy, without_version_check)]
impl UncheckedResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

/// An integer column that versions the records, which each save increments. `user_id` stands in
/// for a column such as `lock_version`.
#[halogen::resource(model = Post, policy = PostPolicy, version = Post::user_id)]
impl CountedResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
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
        form.components((TextInput::new(title),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

/// A resource with record actions, one with a modal over a derived input.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl ActedResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ChangeAuthor>().add::<Archive>()
    }
}

#[derive(halogen::Action)]
struct ChangeAuthor;

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
struct ChangeAuthorInput {
    user_id: i64,
    r#type: Option<String>,
}

impl Action<ActedResource> for ChangeAuthor {
    type Input = ChangeAuthorInput;

    fn definition(
        definition: ActionDefinition<Post, ChangeAuthorInput>,
    ) -> ActionDefinition<Post, ChangeAuthorInput> {
        definition
            .schema((
                TextInput::new(ChangeAuthorInput::user_id).required(),
                TextInput::new(ChangeAuthorInput::r#type),
            ))
            .visible(|post| !post.published)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::update(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: ChangeAuthorInput) -> laravel::Result<ActionResult> {
        post.update().user_id(input.user_id).await?;
        Ok(ActionResult::default())
    }
}

#[derive(halogen::Action)]
struct Archive;

impl Action<ActedResource> for Archive {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition.label("Put away").requires_confirmation()
    }

    async fn authorize(_user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::default())
    }
}

fn main() {
    let acted = Resource::<User>::schema(&ActedResource::new());
    let actions = serde_json::to_value(&acted.table.record_actions).unwrap();
    assert_eq!(actions[0]["name"], "change-author");
    assert_eq!(actions[0]["label"], "Change author");
    assert_eq!(actions[0]["schema"][1]["name"], "type");
    assert_eq!(actions[1]["name"], "archive");
    assert_eq!(actions[1]["label"], "Put away");
    let Ok(input) = <ChangeAuthorInput as halogen::Input>::decode(serde_json::from_str(r#"{ "user_id": "7" }"#).unwrap())
    else {
        panic!("a numeric string decodes as an integer field");
    };
    assert_eq!((input.user_id, input.r#type), (7, None));

    std::panic::set_hook(Box::new(|_| {}));
    let panic = std::panic::catch_unwind(IndirectResource::new).err().expect("`new` panics");
    assert_eq!(
        panic.downcast_ref::<String>().map(String::as_str),
        Some("IndirectResource can't save the form field `title`: write its column as `Post::title` in `form()`")
    );
    let panic = std::panic::catch_unwind(UserResource::new).err().expect("`new` panics");
    assert_eq!(
        panic.downcast_ref::<String>().map(String::as_str),
        Some("UserResource can't check that `password` is unique: `Rule::unique` can't look up its column's type")
    );
    let _ = std::panic::take_hook();

    let categories = CategoryResource::new();
    assert_eq!(Resource::<User>::schema(&categories).record_route_key_name, "slug");

    let posts = PostResource::new();
    let schema = Resource::<User>::schema(&posts);
    assert_eq!(
        (schema.slug.as_str(), schema.model_label.as_str(), schema.navigation_label.as_str()),
        ("posts", "post", "Posts")
    );
    assert_eq!(schema.record_route_key_name, "id");
    assert_eq!(Resource::<User>::model(&posts), std::any::TypeId::of::<Post>());
    assert_eq!(
        Resource::<User>::relationships(&posts),
        [("user_id", std::any::TypeId::of::<User>())]
    );
    assert!(Resource::<User>::relationships(&categories).is_empty());
    // A relationship filter is keyed by its relation.
    assert_eq!(
        Resource::<User>::relationships(&WholePostResource::new()),
        [("user", std::any::TypeId::of::<User>())]
    );

    assert_eq!(Resource::<User>::slug(&ScopedResource::new()), "posts");
    assert_eq!(Resource::<User>::slug(&UncheckedResource::new()), "posts");
    assert_eq!(Resource::<User>::slug(&CountedResource::new()), "posts");

    let articles = ArticleResource::default();
    let schema = Resource::<User>::schema(&articles);
    assert_eq!(Resource::<User>::slug(&articles), "articles");
    assert_eq!(schema.navigation_label, "Writing");
    assert_eq!(Resource::<User>::navigation_label(&articles), "Writing");
    assert_eq!(Resource::<User>::navigation_icon(&articles), Some(Icon::Newspaper));
    assert_eq!(Resource::<User>::navigation_icon(&posts), None);
    assert_eq!(schema.record_title_attribute.as_deref(), Some("title"));
}
