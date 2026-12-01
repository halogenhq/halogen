use halogen::form::{DateTimePicker, Form, Select, TextInput, Textarea, Toggle};
use halogen::table::{BooleanColumn, DateColumn, Table, TernaryFilter, TextColumn};
use laravel::validation::Rule;

use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, navigation_icon = "newspaper", record_title_attribute = "title")]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.schema((
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .required(),
            TextInput::make(Post::title).required().rule(Rule::max_length(255)),
            Textarea::make(Post::body).column_span_full(),
            Toggle::make(Post::published),
            DateTimePicker::make(Post::published_at),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::make(Post::id).label("ID").sortable().toggleable(),
                TextColumn::make(Post::title).sortable().searchable(),
                TextColumn::make(Post::slug).toggleable(),
                BooleanColumn::make(Post::published),
                DateColumn::make(Post::published_at).sortable(),
            ))
            .filters((
                TernaryFilter::make(Post::published),
                TernaryFilter::make(Post::published_at).name("scheduled"),
            ))
    }
}
