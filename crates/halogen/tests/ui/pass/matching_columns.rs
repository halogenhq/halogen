#[path = "../support/mod.rs"]
mod support;

use halogen::form::{Checkbox, DateTimePicker, Form, Select, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Color, Icon};
use laravel::hash::PasswordHash;
use laravel::time::{Timestamp, civil};
use sqlx::types::Json;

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
});

fn main() {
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
        TextInput::new(Post::title).prefix("https://").suffix(".com"),
        Textarea::new(Post::body).rows(3).autosize(),
        Toggle::new(Post::published).on_label("On").off_label("Off"),
        Checkbox::new(Post::published).default(true).accepted(),
        DateTimePicker::new(Post::expires_on),
        DateTimePicker::new(Post::starts_on).without_time(),
        DateTimePicker::new(Post::created_at).without_time(),
        Select::new(Post::status).options([("draft", "Draft")]).default("draft"),
        Select::new(Post::tags).options([("rust", "Rust")]).multiple().searchable(),
        Select::new(Post::scores).options([(1, "One")]).multiple(),
    ));
    let _ = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::id).sortable(),
            TextColumn::new(Post::title).searchable(),
            TextColumn::new(Post::body).badge().searchable().toggleable(),
            TextColumn::new(Post::title).badge().colors([("draft", Color::Gray)]).color(Color::Primary),
            TextColumn::new(Post::status).colors([(Some("draft".to_owned()), Color::Gray)]),
            TextColumn::new(Post::published).badge().colors([(true, Color::Success)]),
            IconColumn::new(Post::published).boolean(),
            IconColumn::new(Post::published).true_icon(Icon::Eye).false_color(Color::Gray),
            IconColumn::new(Post::id).icons([(1, Icon::Star)]).colors([(1, Color::Warning)]),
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
