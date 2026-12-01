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
        TextInput::make(Post::title),
        TextInput::make(Post::secret).password(),
        Textarea::make(Post::body),
        Toggle::make(Post::published),
        DateTimePicker::make(Post::published_at),
        DateTimePicker::make(Post::created_at),
        Select::make(Post::id),
        Select::relationship(Post::id, Post::title),
    ));
    let _ = Table::<Post>::new()
        .columns((
            TextColumn::make(Post::id).sortable(),
            TextColumn::make(Post::title).searchable(),
            BadgeColumn::make(Post::body).searchable().toggleable(),
            BooleanColumn::make(Post::published),
            DateColumn::make(Post::published_at).sortable(),
        ))
        .filters((
            TernaryFilter::make(Post::published),
            TernaryFilter::make(Post::published_at),
            TernaryFilter::make(Post::featured),
            SelectFilter::make(Post::title),
        ));
}
