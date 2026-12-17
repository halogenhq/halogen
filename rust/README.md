# halogen-tags

Spatie's tags in a Halogen panel. A model that carries tags implements `spatie_tags::HasTags`, and `Tags` names one type of them:

```rust
use halogen_tags::{Tags, TagsPage, TagsPlugin, TagsUser};

fn topics() -> Tags<Meetup> {
    Tags::of_type("topic").creates_tags_for(MeetupPolicy::create_topics)
}

form.components((topics().input("topics").label("Topics"),))
table.columns((topics().column("topic_names"),)).filters((topics().filter::<User>("topics"),))
infolist.components((topics().entry("topic_names"),))

impl TagsUser for User {
    fn can_manage_tags(&self) -> bool {
        self.role == Role::Editor
    }
}

Panel::new(AdminPolicy::view_panel).plugin_with(
    TagsPlugin::default()
        .page(TagsPage::of_type("topic").plural_model_label("Topics"))
        .owner::<Meetup>(),
)
```

## The field, the column and the entry

- The field's value is `[{ "id": 3, "name": "Rust" }]`, and a new tag is `{ "name": "ai" }`, which a save creates for a user whom `creates_tags_for` allows.
- The field searches its type's tags in the reader's locale through its options, and writes its type alone through Spatie's `sync_with_type`.
- The column and the entry show the names of the type's tags as badges, read for a page's records at once.
- A `ReplicateAction` gives the copy the source's tags, and an import column takes a cell of names separated by commas, each the type's tag of that name or a new one.

## The filter

`filter::<User>(name)` keeps the records with any of the chosen tags, through Spatie's `with_any_tags`, and `filter_matching_all::<User>(name)` those with every one of them, through `with_all_tags`. `User` is the panel's user. A filter offers the type's tags as the user types, and a tag of another type in the URL filters by nothing.

## The Tags pages

`TagsPlugin::page(TagsPage::of_type("topic"))` adds the page of a type's tags at `{panel}/topic-tags`, or at the `slug` you give it. It lists the tags with how many records carry them, in the order that Spatie keeps, which a drag changes. **Rename** names a tag in each language, and refuses a name that another tag of the type has in that language. **Delete** removes a tag, and Spatie's foreign key takes it off every record. The users whom `TagsUser::can_manage_tags` lets open it.

## Tenants

Spatie's tags have no tenant column, so under a tenant each type is the tenant's own, stored as `topic:Publication:3` from `halogen::tenancy::id()`, and the untyped tags under the tenant alone. `shared_type("language")` keeps one set of a type's tags for every tenant, and `shared_untyped()` the untyped ones.

## A deleted owner

`owner::<Meetup>()` registers Spatie's listener of `Meetup`'s `Deleted` event, which takes a deleted meetup's tags off it. Name each model whose tags a field writes. A delete of a query bypasses it, as it does every model event.

## Installation

The plugin brings Spatie's `tags` and `taggables` tables. An application that has them already marks the migration `2026_12_17_000000_create_tags_tables` as run. It reads the assignments' table from Spatie's `Config`.

It requires Halogen 0.5.0 and `spatie-laravel-tags` 0.1.4.
