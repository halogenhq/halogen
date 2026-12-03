use halogen::form::{Form, Operation, Select, TextInput, Textarea};
use halogen::relation_manager::RelationManagers;
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::widgets::Widgets;
use halogen::{Color, HasOptions, Icon};
use laravel::db::Builder;
use laravel::validation::{Rule, Rules};

use crate::admin::relation_managers::TagsRelationManager;
use crate::admin::widgets::PostsPerWeek;
use crate::models::{Category, Post, PostPolicy, Stage, User};

/// The magazine's articles, from pitch to publication. Writers reach only their own.
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    view = true,
    version = Post::lock_version,
    navigation_icon = Icon::Newspaper,
    navigation_group = "Newsroom",
    navigation_sort = 1,
    record_title_attribute = "title"
)]
impl PostResource {
    fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.when(user.role.is_writer(), |query| query.filter(Post::user_id.eq(user.id)))
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .required()
                .hidden_on(Operation::Edit),
            TextInput::new(Post::title).required().max_length(255).autofocus(),
            Textarea::new(Post::excerpt).rows(3).max_length(500),
            Select::new(Post::stage).enum_options().default(Stage::Draft),
            Select::relationship(Post::category_id, Category::name).label("Category"),
        ))
    }

    /// A new post's author is the staff member who creates it.
    fn rules(user: &User, _record: Option<&Post>) -> Rules {
        Rules::new().field("user_id", [Rule::one_of([user.id.to_string()])])
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
            TextColumn::new(Post::title).sortable().searchable(),
            TextColumn::new(Post::stage)
                .badge()
                .labels(Stage::options())
                .colors([(Stage::InReview, Color::Warning), (Stage::Ready, Color::Success)]),
            TextColumn::relationship(Post::user, User::name).label("Author"),
            IconColumn::new(Post::published).boolean(),
            TextColumn::new(Post::published_at).date_time().sortable(),
        ))
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<PostsPerWeek>()
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<TagsRelationManager>()
    }
}
