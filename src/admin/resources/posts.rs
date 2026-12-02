use halogen::entries::TextEntry;
use halogen::form::{
    Checkbox, DateTimePicker, Form, Grid, Hidden, Operation, Radio, Section, Select, TextInput, Textarea, Toggle, field,
};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Color, Icon};
use laravel::validation::{Rule, Rules};

use crate::models::{Post, PostPolicy, User};

const STATUSES: [(&str, &str); 3] = [("draft", "Draft"), ("review", "In review"), ("published", "Published")];
const TAGS: [(&str, &str); 4] = [
    ("rust", "Rust"),
    ("laravel", "Laravel"),
    ("react", "React"),
    ("release", "Release"),
];

#[halogen::resource(model = Post, policy = PostPolicy, navigation_icon = Icon::Newspaper, record_title_attribute = "title")]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .required()
                .hidden_on(Operation::Edit),
            TextInput::new(Post::title).required().max_length(255),
            Grid::new().columns(2).schema((
                Select::new(Post::status).options(STATUSES).default("draft"),
                Select::new(Post::tags).options(TAGS).multiple().searchable(),
            )),
            Textarea::new(Post::body)
                .max_length(5_000)
                .rows(6)
                .autosize()
                .column_span_full(),
            Section::new("Publishing")
                .description("When readers see the post.")
                .collapsible()
                .schema((
                    Toggle::new(Post::published)
                        .on_icon(Icon::Eye)
                        .off_icon(Icon::EyeOff)
                        .on_color(Color::Success),
                    DateTimePicker::new(Post::published_at).visible_when(field(Post::published).is_true()),
                )),
            DateTimePicker::new(Post::expires_on).helper_text("The last day the post is shown."),
            TextInput::new(Post::reading_time)
                .min_value(1)
                .max_value(600)
                .suffix("min")
                .helper_text("In minutes."),
            Checkbox::new(Post::featured).helper_text("Pin the post to the top of the home page."),
            Radio::new(Post::visibility)
                .options([
                    ("public", "Public"),
                    ("members", "Members only"),
                    ("private", "Private"),
                ])
                .descriptions([("members", "Readers who are signed in."), ("private", "Only you.")])
                .default("public")
                .inline(),
            Radio::new(Post::comments_enabled)
                .boolean()
                .default(true)
                .label("Comments"),
            Checkbox::new(Post::sponsored)
                .declined()
                .helper_text("The blog doesn't take sponsored posts.")
                .hidden_on(Operation::Edit),
            halogen::form::DatePicker::new(Post::starts_on).min_date(laravel::time::civil::date(2020, 1, 1)),
            Hidden::new(Post::source).default("panel"),
            TextEntry::new(Post::created_at)
                .label("Created")
                .hidden_on(Operation::Create),
            TextEntry::state("word_count", |post: &Post| {
                post.body.as_deref().unwrap_or_default().split_whitespace().count()
            })
            .label("Words")
            .hidden_on(Operation::Create),
        ))
    }

    /// The policy sees a post as it was before the write, so it can't stop a user from writing
    /// someone else's id: a new post's author must be the user who creates it, and the author of
    /// an existing post can't be changed.
    fn rules(user: &User, _record: Option<&Post>) -> Rules {
        Rules::new().field("user_id", [Rule::one_of([user.id.to_string()])])
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::id).label("ID").sortable().toggleable(),
                TextColumn::new(Post::title).sortable().searchable(),
                TextColumn::new(Post::slug).toggleable(),
                IconColumn::new(Post::published).boolean(),
                TextColumn::new(Post::published_at).date_time(),
                TextColumn::new(Post::created_at)
                    .date_time()
                    .label("Created")
                    .sortable()
                    .toggleable(),
            ))
            .filters((
                TernaryFilter::new(Post::published),
                TernaryFilter::new(Post::published_at).name("scheduled"),
                SelectFilter::relationship(Post::user_id, User::name).label("Author"),
            ))
            .cursor_paginate()
    }
}
