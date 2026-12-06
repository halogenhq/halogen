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

Entries are the read-only counterpart of fields: each one shows a single value of a record and never changes it. A resource's `infolist` is made of entries and lays out its View page, and a [form](fields.md) may set some of them among its fields.

An entry is bound to a typed column of the model, such as `Post::title`, as a field is, so its options only compile on the column types they make sense for: `date_time()` on a timestamp, `money("VND")` on a number. Entries format values as [columns](columns.md) do and name their options the same way, so a value looks alike in the list and on the record's own page.

## The infolist

Without an infolist, a resource's [View page](resources.md#the-view-page) shows the resource's form, read-only. Declaring `fn infolist` replaces that form with the infolist's entries, and the page then receives only the values that those entries show. At The Forge, colleagues read a published post this way: the author and the tags come through their relations, the stage shows as a badge, and the dates read in the panel's time zone:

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

Like a form, an infolist places its entries in a grid of two columns. `infolist.columns(..)` changes that number, and `column_span_full()` gives an entry a row to itself.

The stage's badge and the visibility's icon are taken from their enums. `Stage::options()` returns the labels of an enum that derives `halogen::HasOptions`, while `Stage::colors()` and `Visibility::icons()` return the colors and the icons of an enum that derives `HasColor` or `HasIcon` (see [Choices](fields.md#choices)). One enum thus decides how a value looks in the form, in the list and on the View page.

## Available entries

| Entry | Shows | Options of its own |
|---|---|---|
| `TextEntry` | A column of any type | `badge`, `color`, `colors`, `labels`, `icon`, `prefix`, `suffix`, `limit`, `line_clamp`, `copyable`; on a number, `numeric` and `money`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time` and `since`; on a list, `list`, `bulleted` and `limit_list` |
| `TextEntry::relationship(Post::user, User::name)` | A column of the related record, or of each of the related records | Those of `TextEntry` |
| `TextEntry::state("word_count", \|post: &Post\| ..)` | A value that a closure computes from the record | Those of `TextEntry` |
| `IconEntry` | A column of any type, drawn as an icon | `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageEntry` | The URL or path of an image, a list of them, or an `Option` of one | `alt` or `decorative`, one of which is required; `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked` and `limit` |
| `KeyValueEntry` | A `Json<BTreeMap<String, String>>` column | `key_label`, `value_label` |
| `RepeatableEntry::relationship(Post::comments)` | The records of a relation to many | `schema`, `columns`, `grid`, `max_items_for_processing`, `without_max_items_for_processing` |

A value that none of these shows the way you need is a [custom entry](plugins.md#custom-fields-columns-and-entries). Its Rust type names the component and types its props, and your asset module draws it, as a component of the panel's [renderer](renderers.md), which with `halogen-react` is a React component, or as a custom element, which needs no framework and runs under every renderer.

## Options of every entry

Whatever its kind, an entry takes these options:

- `label` replaces the label, which is otherwise the entry's name in sentence case. It takes plain words, or a key of the application's [catalog](panel.md#languages) for a label in the user's language. `hidden_label()` hides the label on screen but keeps it for screen readers, and `inline_label()` sets it beside the value instead of above it.
- `placeholder` shows muted text where the record has no value, `helper_text` adds a line of help under the entry, and `tooltip` explains it on hover.
- `alignment` aligns the value, while `column_span`, `column_span_full` and `column_start` position the entry in its grid.
- `hidden_on` and `visible_on` remove an entry, and its value along with it, from the pages they name.
- `url(|record| ..)` turns the value into a link, and `open_url_in_new_tab()` opens it in another tab. Only a relative URL, or one with the `http`, `https`, `mailto` or `tel` scheme, becomes a link.

## Text entries

A `TextEntry` formats its value as a [text column](columns.md#text-columns) does, with the same `badge`, `colors` and `labels`. A timestamp reads in the viewer's locale and in the [panel's time zone](panel.md#time-zones). A `civil::Date` or `civil::DateTime` holds a calendar date or a wall time with no zone attached, so it reads the same wherever the viewer is.

`TextEntry::state` gives a name of its own to a value that a closure computes from the record, such as a post's word count. A list reads as its items separated by commas; `list()` gives each item a line of its own, and `bulleted()` starts each of those lines with a bullet. On a subscriber's page, the newsletter editions they receive are listed this way:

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

Two entries follow a model's relations:

- `TextEntry::relationship(Post::user, User::name)` shows a column of the related record. Through a relation to many records, as in `TextEntry::relationship(Post::tags, Tag::handle)`, it shows that column of every related record as a list, which `limit_list` can shorten.
- `RepeatableEntry::relationship(Venue::meetups)` repeats the entries of its `schema` for each related record. `columns(2)` lays out the entries of each item in two columns, and `grid(2)` puts the items themselves side by side; without it they stack. A repeatable entry processes no more than 1,000 related records, and when there are more, the View page fails with a `413` rather than show only part of them. `max_items_for_processing` sets another limit, and `without_max_items_for_processing` lifts it.

The View page loads each relation that its entries show in one query, through the resource of the related model, which is also where a relationship select or filter takes its options from. A related record therefore shows only when it is within that resource's [`query` scope](resources.md#scoping-the-records), and only to a user whom that resource's policy allows to `view_any`; otherwise the entry shows its placeholder. A related model with no resource in the panel shows all of its records. The Forge's moderators have no staff list, for instance, so a post's View page shows them its tags and comments but not its author.

A venue's page sets out its details and the meetups it hosts:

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

A `KeyValueEntry` shows a JSON map of text as a table of two columns, the keys and their values, headed "Key" and "Value" unless `key_label` and `value_label` give other headings. It is the read-only side of the [`KeyValue`](fields.md#lists-and-blocks) field.

## Icons, images and maps

`IconEntry` and `ImageEntry` show a value the way an [icon or image column](columns.md#icon-and-image-columns) does and take the same options. An `ImageEntry`, too, requires either `alt` or `decorative`. A file on a private disk shows through a signed URL that expires after 30 minutes.

Anything that no entry shows is a [custom entry](plugins.md#custom-fields-columns-and-entries). At The Forge, a venue's place on a static map is one: a React component of the application's own, which `halogen-react` draws. Written as a custom element instead, the same entry would draw under any [renderer](renderers.md).

## Sections and lazy loading

An infolist groups its entries with the layouts of a form, `Section`, `Grid`, `Fieldset`, `Group` and `Tabs` (see [Layouts](fields.md#layouts)). `Section::lazy()` holds back a section's entries until the section scrolls into view, rather than loading them with the record, so a post's comments never slow down the post's page. A lazy section nested in another one holds back its own entries in the same way.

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

Some entries can also stand among a form's fields, to show read-only information next to them: a `TextEntry` or an `IconEntry` of a column, a `TextEntry::state` computed from the record, a `KeyValueEntry`, and a [custom entry](plugins.md#custom-fields-columns-and-entries). The form neither validates nor writes them, and each needs a name that no field of the form already uses. Since there is no record yet on the create page, `hidden_on(Operation::Create)` keeps them off it.

Relationship, repeatable and image entries depend on what the View page loads along with the record, so they belong in an infolist only; a form that contains one fails to compile.

On a post's edit page, the form shows when the post was created and how many words it holds:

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
