#[path = "../support/mod.rs"]
mod support;

use halogen::form::{DateTimePicker, Form, Select, TextInput, Textarea, Toggle};
use halogen::table::{BadgeColumn, BooleanColumn, DateColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use laravel::hash::PasswordHash;
use laravel::time::Timestamp;

support::model!(Post {
    id: i64,
    title: String,
    body: Option<String>,
    secret: PasswordHash,
    published: bool,
    featured: Option<bool>,
    published_at: Option<Timestamp>,
    created_at: Timestamp,
});

fn main() {
    let _ = Form::<Post>::new().schema((
        TextInput::new(Post::title),
        TextInput::new(Post::secret).password(),
        Textarea::new(Post::body),
        Toggle::new(Post::published),
        DateTimePicker::new(Post::published_at),
        DateTimePicker::new(Post::created_at),
        Select::new(Post::id),
        Select::relationship(Post::id, Post::title),
    ));
    let _ = Table::<Post>::new()
        .columns((
            TextColumn::new(Post::id).sortable(),
            TextColumn::new(Post::title).searchable(),
            BadgeColumn::new(Post::body).searchable().toggleable(),
            BooleanColumn::new(Post::published),
            DateColumn::new(Post::published_at).sortable(),
        ))
        .filters((
            TernaryFilter::new(Post::published),
            TernaryFilter::new(Post::published_at),
            TernaryFilter::new(Post::featured),
            SelectFilter::new(Post::title),
        ));
}
