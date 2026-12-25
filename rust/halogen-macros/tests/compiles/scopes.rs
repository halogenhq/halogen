//! The closures over a model's query: a scope of the model as it is, one written in place, and one that takes the user.

use crate::support::{Post, PostPolicy, User};
use halogen::Lens;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{QueryFilter, Sort, SortDirection, Tab, Table, TextColumn};
use laravel::db::Builder;

impl Post {
    fn live(query: Builder<Self>) -> Builder<Self> {
        query.filter(Post::published.eq(true))
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, slug = "scoped-posts")]
impl halogen::ResourceHooks for ScopedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required(),
            Select::relationship(Post::user_id, User::name).scope(|query| query.filter(User::name.ne("Root"))),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title),))
            .filters((
                QueryFilter::new("live").scope(Post::live),
                QueryFilter::new("untitled").scope(|query: Builder<Post>| query.filter(Post::title.eq(""))),
                QueryFilter::new("mine")
                    .query_with(|query: Builder<Post>, user: &User| query.filter(Post::user_id.eq(user.id))),
            ))
            .tabs([
                Tab::new("all"),
                Tab::new("live").scope(Post::live),
                Tab::<Post>::new("draft").scope(|query| query.filter(Post::published.eq(false))),
                Tab::<Post>::new("mine").query_with(|query, user: &User| query.filter(Post::user_id.eq(user.id))),
            ])
            .default_sort_by([Sort::<Post>::named("newest", SortDirection::Desc)
                .order_with(|query, direction| query.order_by(Post::id.expr().order(direction)))])
    }

    fn lenses() -> Vec<Lens<Post>> {
        vec![
            Lens::new("live")
                .table(|table: Table<Post>| table.columns((TextColumn::new(Post::title),)))
                .scope(|query| query.filter(Post::published.eq(true))),
        ]
    }
}
