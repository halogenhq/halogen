# halogen-tags

Spatie's tags in a Halogen panel. A model that carries tags implements `spatie_tags::HasTags`, and `Tags` names one type of them:

```rust
use halogen_tags::{Tags, TagsPlugin};

fn topics() -> Tags<Meetup> {
    Tags::of_type("topic").creates_tags_for(MeetupPolicy::create_topics)
}

form.components((topics().input("topics").label("Topics"),))
table.columns((topics().column("topic_names"),))
infolist.components((topics().entry("topic_names"),))

Panel::new(AdminPolicy::view_panel).plugin::<TagsPlugin>()
```

- The field's value is `[{ "id": 3, "name": "Rust" }]`, and a new tag is `{ "name": "ai" }`, which a save creates for a user whom `creates_tags_for` allows.
- The field searches its type's tags in the reader's locale through its options, and writes its type alone through Spatie's `sync_with_type`.
- The plugin brings Spatie's `tags` and `taggables` tables. An application that has them already marks the migration `2026_12_17_000000_create_tags_tables` as run.

It requires Halogen 0.5.0 and `spatie-laravel-tags` 0.1.4.
