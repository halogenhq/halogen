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

An entry shows a value of a record and writes nothing. A resource's `infolist` lays out entries on its View page, and a [form](fields.md) can show some of them beside its fields. An entry takes a typed column, such as `Post::title`, as a field does, and its options compile only for the column types they fit: `date_time()` on a timestamp, `money("VND")` on a number. Entries format values as [columns](columns.md) do, with the same names.

## The infolist

A resource's [View page](resources.md#the-view-page) shows its form read-only, or the entries of its `infolist` when it has one, and receives only the values that the infolist shows. The Forge's colleagues read a published post this way, with its author and tags through their relations, its stage as a badge and its dates in the panel's time zone:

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

An infolist lays its entries out in two columns, as a form does, unless `infolist.columns(..)` sets another count, and `column_span_full()` gives an entry the whole row. The stage's badge and the visibility's icon come from the enums themselves: `Stage::options()` gives the labels of an enum that derives `halogen::HasOptions`, and `Stage::colors()` and `Visibility::icons()` the colors and icons of one that derives `HasColor` and `HasIcon` (see [Choices](fields.md#choices)), so a value looks the same on the form, in the list and on the View page.

## Available entries

| Entry | Column types | Options of its own |
|---|---|---|
| `TextEntry` | Any | `badge`, `color`, `colors`, `labels`, `icon`, `prefix`, `suffix`, `limit`, `line_clamp`, `copyable`; on a number, `numeric`, `money`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time`, `since`; on a list, `list`, `bulleted`, `limit_list` |
| `TextEntry::relationship(Post::user, User::name)` | A column of a related record, or of each related record | as `TextEntry` |
| `TextEntry::state("word_count", \|post: &Post\| ..)` | What the closure computes from the record | as `TextEntry` |
| `IconEntry` | Any | `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageEntry` | An image's URL or path, a list of them, or an `Option` of one | `alt` or `decorative`, which it needs; `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked`, `limit` |
| `KeyValueEntry` | `Json<BTreeMap<String, String>>` | `key_label`, `value_label` |
| `RepeatableEntry::relationship(Post::comments)` | The records of a relation that relates many | `schema`, `columns`, `grid`, `max_items_for_processing`, `without_max_items_for_processing` |

An entry of your own, whose content is your React, is a [custom entry](plugins.md#custom-fields-columns-and-entries).

## Options of every entry

Every entry has `label`, which defaults to its name in sentence case and takes words or a key of the application's [catalog](panel.md#languages), `hidden_label`, which screen readers still read, `inline_label`, which shows the label beside the value rather than above it, `placeholder`, which shows for an empty value, `helper_text`, `tooltip`, `alignment`, the grid options `column_span`, `column_span_full` and `column_start`, and `hidden_on` and `visible_on`, which leave it off a page, with its value. `url(|record| ..)` links the value, and `open_url_in_new_tab()` opens the link in a new tab; it links only to a relative URL or an `http`, `https`, `mailto` or `tel` one.

## Text entries

`TextEntry` formats a value as a [text column](columns.md#text-columns) does, with the same `badge`, `colors` and `labels`: an instant in the viewer's locale and the [panel's time zone](panel.md#time-zones), and a date or a wall time as it is, in every zone. `TextEntry::state` shows what a closure computes from the record, under a name of its own, such as a post's word count, and `list()` with `bulleted()` shows a list one item per line, as a subscriber's editions:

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

`TextEntry::relationship(Post::user, User::name)` shows a column of the record that a relation relates, and `TextEntry::relationship(Post::tags, Tag::handle)` the column of each record that a relation of many relates, as a list that `limit_list` cuts. `RepeatableEntry::relationship(Venue::meetups)` repeats its `schema` of entries for each record that a relation of many relates: `columns(2)` lays out each item's entries in two columns, and `grid(2)` lays out the items themselves. An entry of more than 1,000 related records fails the View page with a `413` rather than showing some of them, unless `max_items_for_processing` raises the limit or `without_max_items_for_processing` lifts it.

The View page loads each relation that its entries show with one query, through the resource of the related model, as a relationship select or filter offers that resource's records. An entry shows only the related records within that resource's [`query` scope](resources.md#scoping-the-records), and to a user whom its policy doesn't allow to `view_any`, none: the entry shows its placeholder. A relation whose related model has no resource in the panel shows all of its records. So The Forge's moderators, who have no staff list, see a post's tags and comments on its View page but not its author. A venue's page lists its meetups:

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

`KeyValueEntry` shows a JSON map of text as a table of keys and values, as a [`KeyValue`](fields.md#lists-and-blocks) field edits it.

## Icons, images and maps

`IconEntry` and `ImageEntry` show a value as an [icon or image column](columns.md#icon-and-image-columns) does, with the same options, and an `ImageEntry` needs `alt` or `decorative` too. A file on a private disk shows through a signed URL that lasts 30 minutes. A venue's static map is a [custom entry](plugins.md#custom-fields-columns-and-entries) of The Forge's own React.

## Sections and lazy loading

Layouts arrange entries as they arrange fields: `Section`, `Grid`, `Fieldset`, `Group` and `Tabs` (see [Layouts](fields.md#layouts)). `Section::lazy()` loads its entries once the section scrolls into view, rather than with the record, so that a post's comments don't hold up its page; a lazy section inside it loads its own entries in turn:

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

A form shows entries beside its fields: a `TextEntry` or an `IconEntry` of a column, a `TextEntry::state` that a closure computes from the record, a `KeyValueEntry`, or a [custom entry](plugins.md#custom-fields-columns-and-entries). They are never validated or written, and their names must differ from the fields' names. `hidden_on(Operation::Create)` leaves them off the create page, which has no record yet. Relationship, repeatable and image entries need what the View page loads with the record, so only an infolist holds them, and a form of one doesn't compile. A post's edit page shows when it was created and how many words it has:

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
