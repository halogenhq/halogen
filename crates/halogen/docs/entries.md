# Entries

- [Introduction](#introduction)
- [The infolist](#the-infolist)
- [Available entries](#available-entries)
- [Options of every entry](#options-of-every-entry)
- [Text entries](#text-entries)
- [Relationships and lists](#relationships-and-lists)
- [Icons, images and maps](#icons-images-and-maps)
- [Sections and lazy loading](#sections-and-lazy-loading)
- [Entries in forms](#entries-in-forms)

## Introduction

An entry displays one value of a record and never writes it. Entries make up a resource's `infolist`, the read-only layout of its View page, and a [form](fields.md) can place some of them among its fields. Like a field, an entry is bound to a typed model column, such as `Post::title`, and its options compile only for the column types they suit: `date_time()` on a timestamp, `money("VND")` on a number. An entry formats its value the way a [column](columns.md) does, and its options carry the same names, so a value reads alike in the list and on the record's page.

## The infolist

A resource's [View page](resources.md#the-view-page) shows the resource's form read-only. A resource that declares `fn infolist` shows its entries there instead, and the page then receives only the values those entries display. The Forge's colleagues read a published post this way: its author and tags through their relations, its stage as a badge, and its dates in the panel's time zone:

```rust
# use app::*;
use halogen::entries::{IconEntry, ImageEntry, Infolist, TextEntry};
use halogen::form::{Form, Section, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Post, PostPolicy, Stage, Tag, User, Visibility};

#[halogen::resource(model = Post, policy = PostPolicy, view = true, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title).column_span_full(),
            TextEntry::relationship(Post::user, User::name).label("Author"),
            TextEntry::new(Post::stage)
                .badge()
                .labels(Stage::options())
                .colors(Stage::colors()),
            TextEntry::relationship(Post::tags, Tag::handle)
                .label("Tags")
                .badge()
                .prefix("#")
                .limit_list(5)
                .placeholder("No tags"),
            IconEntry::new(Post::published).boolean(),
            IconEntry::new(Post::visibility)
                .icons(Visibility::icons())
                .colors(Visibility::colors()),
            TextEntry::new(Post::excerpt)
                .line_clamp(3)
                .placeholder("No excerpt yet")
                .column_span_full(),
            // The `local` disk is private: the cover shows by a signed URL that expires.
            ImageEntry::new(Post::cover)
                .alt("Cover")
                .disk("local")
                .placeholder("No cover")
                .column_span_full(),
            TextEntry::new(Post::canonical_url)
                .label("Canonical URL")
                .placeholder("Written here")
                .url(|post: &Post| post.canonical_url.clone())
                .open_url_in_new_tab()
                .copyable(),
            Section::new("Publishing").schema((
                TextEntry::new(Post::published_at).date_time().placeholder("Not published"),
                TextEntry::new(Post::expires_on).date().placeholder("Never"),
                TextEntry::new(Post::reading_time)
                    .numeric(0)
                    .suffix(" min")
                    .placeholder("Not timed"),
            )),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

The infolist arranges its entries in a grid of two columns, as a form does; `infolist.columns(..)` sets another count, and `column_span_full()` lets an entry take a whole row. The stage's badge and the visibility's icon come from the enums: `Stage::options()` gives the labels of an enum that derives `halogen::HasOptions`, and `Stage::colors()` and `Visibility::icons()` the colors and icons of one that derives `HasColor` and `HasIcon` (see [Choices](fields.md#choices)). A value therefore looks the same in the form, in the list and on the View page.

## Available entries

| Entry | Shows | Options of its own |
|---|---|---|
| `TextEntry` | A column of any type | `badge`, `color`, `colors`, `labels`, `icon`, `prefix`, `suffix`, `limit`, `line_clamp`, `copyable`; on a number, `numeric` and `money`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time` and `since`; on a list, `list`, `bulleted` and `limit_list` |
| `TextEntry::relationship(Post::user, User::name)` | A column of the related record, or of each related record | Those of `TextEntry` |
| `TextEntry::state("word_count", \|post: &Post\| ..)` | What a closure computes from the record | Those of `TextEntry` |
| `IconEntry` | A column of any type, as an icon | `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageEntry` | An image's URL or path, a list of them, or an `Option` of one | `alt` or `decorative`, one of which it requires; `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked` and `limit` |
| `KeyValueEntry` | A `Json<BTreeMap<String, String>>` column | `key_label`, `value_label` |
| `RepeatableEntry::relationship(Post::comments)` | The records of a relation that relates many | `schema`, `columns`, `grid`, `max_items_for_processing`, `without_max_items_for_processing` |

When none of these fits, a [custom entry](plugins.md#custom-fields-columns-and-entries) shows the value your own way. Its Rust type names it and types its props, and your asset module draws it, either as a component of the panel's [renderer](renderers.md), a React component with `halogen-react`, or as a framework-free custom element that every renderer hosts.

## Options of every entry

These options apply to every kind of entry:

- `label` replaces the entry's label, which is its name in sentence case unless set. It takes words, or a key of the application's [catalog](panel.md#languages) for a label in the user's language. `hidden_label()` hides the label from sight while screen readers still read it, and `inline_label()` puts it beside the value rather than above.
- `placeholder` shows muted text when the record has no value, `helper_text` adds a line of help beneath the entry, and `tooltip` explains it on hover.
- `alignment` aligns the value, and `column_span`, `column_span_full` and `column_start` place the entry in its grid.
- `hidden_on` and `visible_on` take an entry off a page, and its value with it.
- `url(|record| ..)` makes the value a link, and `open_url_in_new_tab()` opens that link in a new tab. A URL links only when it is relative or uses `http`, `https`, `mailto` or `tel`.

## Text entries

`TextEntry` formats its value as a [text column](columns.md#text-columns) does, with the same `badge`, `colors` and `labels`. A timestamp shows in the viewer's locale and the [panel's time zone](panel.md#time-zones), while a `civil::Date` or a `civil::DateTime`, a calendar date or a wall time without a zone, reads the same everywhere.

`TextEntry::state` shows a value that a closure computes from the record, under a name of its own, such as a post's word count. A list shows its items separated by commas, `list()` puts one item on each line, and `bulleted()` marks each line with a bullet. A subscriber's page lists the newsletter editions they receive:

```rust
# use app::*;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::Icon;

use crate::models::{EDITIONS, Subscriber, SubscriberPolicy};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, view = true, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((TextInput::new(Subscriber::email).email().required().unique(),))
    }

    fn infolist(infolist: Infolist<Subscriber>) -> Infolist<Subscriber> {
        infolist.components((
            TextEntry::new(Subscriber::email).icon(Icon::Mail).inline_label().copyable(),
            TextEntry::state("editions", |subscriber: &Subscriber| {
                subscriber
                    .interests
                    .0
                    .iter()
                    .filter_map(|key| EDITIONS.iter().find(|(edition, _)| edition == key))
                    .map(|(_, name)| name.to_string())
                    .collect::<Vec<_>>()
            })
            .list()
            .bulleted()
            .placeholder("No edition"),
            TextEntry::new(Subscriber::confirmed_at)
                .label("Confirmed")
                .date_time()
                .placeholder("Not yet"),
        ))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email).sortable().searchable(),))
    }
}
# fn main() {}
```

## Relationships and lists

Two entries reach through a model's relations:

- `TextEntry::relationship(Post::user, User::name)` shows a column of the related record. Through a relation that relates many, as `TextEntry::relationship(Post::tags, Tag::handle)`, it shows that column of each related record as a list, which `limit_list` shortens.
- `RepeatableEntry::relationship(Venue::meetups)` repeats the entries of its `schema` once for each related record. `columns(2)` arranges each item's entries in two columns, and `grid(2)` arranges the items themselves side by side; they stack otherwise. A repeatable entry processes at most 1,000 related records: with more, the View page fails with a `413` rather than show some of them. `max_items_for_processing` changes the limit, and `without_max_items_for_processing` removes it.

The View page loads each relation that its entries show with one query, through the resource of the related model, the same resource that a relationship select or filter takes its options from. An entry therefore shows only the related records within that resource's [`query` scope](resources.md#scoping-the-records), and none to a user whom that resource's policy doesn't allow to `view_any`; the entry then shows its placeholder. When the related model has no resource in the panel, the entry shows all of its records. The Forge's moderators have no staff list, so on a post's View page they see its tags and comments but not its author.

A venue's page shows its details and lists the meetups it hosts:

```rust
# use app::*;
use halogen::entries::{ImageEntry, Infolist, KeyValueEntry, RepeatableEntry, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::schema::Alignment;
use halogen::table::{Table, TextColumn};
use halogen::Icon;

use crate::models::{Meetup, Venue, VenuePolicy};

#[halogen::resource(model = Venue, policy = VenuePolicy, view = true, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn infolist(infolist: Infolist<Venue>) -> Infolist<Venue> {
        infolist.components((
            TextEntry::new(Venue::address).inline_label().icon(Icon::MapPin),
            TextEntry::new(Venue::capacity)
                .inline_label()
                .numeric(0)
                .suffix(" seats")
                .alignment(Alignment::End),
            ImageEntry::new(Venue::photos)
                .alt("Photo of the venue")
                .disk("public")
                .stacked()
                .limit(4)
                .size(96)
                .placeholder("No photos")
                .column_span_full(),
            KeyValueEntry::new(Venue::details)
                .key_label("Detail")
                .value_label("Value")
                .column_span_full(),
            RepeatableEntry::relationship(Venue::meetups)
                .label("Meetups")
                .placeholder("No meetups yet")
                .grid(2)
                .schema((
                    TextEntry::new(Meetup::title).hidden_label(),
                    TextEntry::new(Meetup::starts_at).label("Starts").date_time(),
                    TextEntry::new(Meetup::price).label("Entry").money("VND").placeholder("Free"),
                ))
                .column_span_full(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name).sortable().searchable(),))
    }
}
# fn main() {}
```

`KeyValueEntry` shows a JSON map of text as a two-column table of keys and values, headed "Key" and "Value" unless `key_label` and `value_label` say otherwise. It is the read-only counterpart of the [`KeyValue`](fields.md#lists-and-blocks) field.

## Icons, images and maps

`IconEntry` and `ImageEntry` show a value as an [icon or image column](columns.md#icon-and-image-columns) does, with the same options, and an `ImageEntry` likewise requires `alt` or `decorative`. A file on a private disk shows through a signed URL that lasts 30 minutes.

Content that no entry covers is a [custom entry](plugins.md#custom-fields-columns-and-entries). The Forge shows a venue's place on a static map this way, with a React component of its own that `halogen-react` draws; the same entry written as a custom element would draw on any [renderer](renderers.md).

## Sections and lazy loading

An infolist arranges its entries with the layouts a form uses: `Section`, `Grid`, `Fieldset`, `Group` and `Tabs` (see [Layouts](fields.md#layouts)). `Section::lazy()` defers a section's entries: the page loads them when the section scrolls into view rather than with the record, so a post's comments don't slow down its page. A lazy section nested inside it defers its own entries in turn.

```rust
# use app::*;
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{Form, Section, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Comment, Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, view = true, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title).column_span_full(),
            Section::new("Activity").lazy().collapsible().schema((
                TextEntry::new(Post::created_at).label("Created").since(),
                TextEntry::new(Post::updated_at).label("Updated").date_time(),
                RepeatableEntry::relationship(Post::comments)
                    .label("Comments")
                    .placeholder("No comments yet")
                    .schema((
                        TextEntry::new(Comment::body).hidden_label().column_span_full(),
                        TextEntry::new(Comment::created_at).label("Written").since(),
                    ))
                    .column_span_full(),
            )),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

## Entries in forms

A form can show read-only information beside its fields with these entries: a `TextEntry` or an `IconEntry` of a column, a `TextEntry::state` computed from the record, a `KeyValueEntry`, and a [custom entry](plugins.md#custom-fields-columns-and-entries). The form never validates or writes them, and each needs a name that no field of the form uses. The create page has no record yet, so `hidden_on(Operation::Create)` keeps them off it. Relationship, repeatable and image entries rely on what the View page loads with the record, so they belong to an infolist only, and a form that holds one doesn't compile.

A post's edit page shows when the post was created and how many words it has:

```rust
# use app::*;
use halogen::entries::TextEntry;
use halogen::form::{Form, Operation, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            TextEntry::new(Post::created_at)
                .label("Created")
                .date_time()
                .hidden_on(Operation::Create),
            TextEntry::state("word_count", |post: &Post| {
                post.content.as_deref().unwrap_or_default().split_whitespace().count()
            })
            .label("Words")
            .hidden_on(Operation::Create),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```
