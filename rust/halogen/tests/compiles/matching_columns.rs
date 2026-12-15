use crate::support;
use halogen::entries::TextEntry;
use halogen::form::{Checkbox, DatePicker, DateTimePicker, Form, Radio, Select, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Color, Icon};
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::time::{Timestamp, civil};

support::model!(Post {
    id: i64,
    title: String,
    body: Option<String>,
    secret: PasswordHash,
    published: bool,
    featured: Option<bool>,
    published_at: Option<Timestamp>,
    created_at: Timestamp,
    expires_on: Option<civil::Date>,
    starts_on: civil::Date,
    status: Option<String>,
    tags: Json<Vec<String>>,
    scores: Option<Vec<i64>>,
    views: i32,
    reading_time: Option<i16>,
    rating: Option<f64>,
    weight: f32,
});

#[test]
fn fields_take_columns_of_their_types() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::title),
        TextInput::new(Post::secret).password(),
        Textarea::new(Post::body),
        Toggle::new(Post::published),
        DateTimePicker::new(Post::published_at),
        DateTimePicker::new(Post::created_at),
        Select::new(Post::id),
        Select::relationship(Post::id, Post::title),
    ));
    let _ = Form::<Post>::new().components((
        Select::relationship(Post::id, Post::title)
            .query_with(|mut query, _user: &String| {
                query.push("published");
                query
            })
            .searchable_columns([Post::title])
            .searchable_columns([Post::status])
            .option_label_with(|_: &Post| "Post")
            .ignore_record()
            .preload(),
        Select::new(Post::status)
            .options([("draft", "Draft")])
            .option_groups([("Done", [("published", "Published")])])
            .disabled_options_with(|status| status == "published"),
        Select::new(Post::tags)
            .options([("rust", "Rust")])
            .min_items(1)
            .max_items(2),
        Select::new(Post::published).boolean().default(true),
    ));
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::title).prefix("https://").suffix(".com"),
        Textarea::new(Post::body).rows(3).autosize(),
        Toggle::new(Post::published)
            .on_icon(Icon::Eye)
            .off_icon(Icon::EyeOff)
            .on_color(Color::Success)
            .off_color(Color::Danger)
            .without_inline(),
        Checkbox::new(Post::published).default(true).accepted(),
        DateTimePicker::new(Post::expires_on),
        DateTimePicker::new(Post::starts_on).without_time(),
        DateTimePicker::new(Post::created_at).without_time(),
        Select::new(Post::status).options([("draft", "Draft")]).default("draft"),
        Select::new(Post::tags)
            .options([("rust", "Rust")])
            .multiple()
            .searchable(),
        Select::new(Post::scores).options([(1, "One")]).multiple(),
    ));
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::views).numeric().min_value(0),
        TextInput::new(Post::views).max_value(1_000).step(10).default(5),
        TextInput::new(Post::reading_time).min_value(1).default(5),
        TextInput::new(Post::rating).integer().min_value(0.5).default(4.5),
        TextInput::new(Post::weight).step(0.5),
        TextInput::new(Post::secret).password().revealable().min_length(8),
        TextInput::new(Post::title).password().revealable(),
        TextInput::new(Post::body).numeric().default("12"),
        TextEntry::new(Post::created_at).label("Created"),
        TextEntry::new(Post::tags),
        TextEntry::computed("words", |_: &Post| 3),
    ));
    let _ = Form::<Post>::new().components((
        Checkbox::new(Post::published).declined(),
        Radio::new(Post::published)
            .boolean()
            .descriptions([(true, "Shown")])
            .default(true),
        Radio::new(Post::status)
            .options([("draft", "Draft")])
            .descriptions([("draft", "Hidden")]),
        DatePicker::new(Post::starts_on)
            .min_date(civil::date(2026, 1, 1))
            .max_date(civil::date(2026, 12, 31)),
        DatePicker::new(Post::created_at).default(civil::date(2026, 1, 1)),
        DateTimePicker::new(Post::published_at).min_date(civil::date(2026, 1, 1)),
    ));
    let _ = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::id).sortable(),
            TextColumn::new(Post::title).searchable(),
            TextColumn::new(Post::body).badge().searchable().toggleable(),
            TextColumn::new(Post::title)
                .badge()
                .colors([("draft", Color::Gray)])
                .color(Color::Primary),
            TextColumn::new(Post::status).colors([(Some("draft".to_owned()), Color::Gray)]),
            TextColumn::new(Post::published)
                .badge()
                .colors([(true, Color::Success)]),
            IconColumn::new(Post::published).boolean(),
            IconColumn::new(Post::published)
                .true_icon(Icon::Eye)
                .false_color(Color::Gray),
            IconColumn::new(Post::id)
                .icons([(1, Icon::Star)])
                .colors([(1, Color::Warning)]),
            TextColumn::new(Post::published_at).date_time().sortable(),
            TextColumn::new(Post::created_at).since(),
            TextColumn::new(Post::expires_on).date(),
            TextColumn::new(Post::starts_on).date(),
            TextColumn::new(Post::created_at).time(),
        ))
        .filters((
            TernaryFilter::new(Post::published),
            TernaryFilter::new(Post::published_at),
            TernaryFilter::new(Post::featured),
            SelectFilter::new(Post::title),
        ));
}
