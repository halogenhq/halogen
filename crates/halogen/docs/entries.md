# Entries

- [Introduction](#introduction)
- [The infolist](#the-infolist)
- [Available entries](#available-entries)
- [Options of every entry](#options-of-every-entry)
- [Who sees an entry](#who-sees-an-entry)
- [Actions beside a value](#actions-beside-a-value)
- [Text entries](#text-entries)
- [Articles: Markdown and HTML](#articles-markdown-and-html)
- [Relationships and lists](#relationships-and-lists)
- [Lists in a JSON column](#lists-in-a-json-column)
- [Icons, images and maps](#icons-images-and-maps)
- [Colors and code](#colors-and-code)
- [Sections and lazy loading](#sections-and-lazy-loading)
- [A View page without an infolist](#a-view-page-without-an-infolist)
- [Entries in forms](#entries-in-forms)

## Introduction

Entries are the read-only counterpart of fields: each one shows a single value of a record and never changes it. A resource's `infolist` is made of entries and lays out its View page, and a [form](fields.md) may set some of them among its fields.

An entry is bound to a typed column of the model, such as `Post::title`, as a field is, so its options only compile on the column types they make sense for: `date_time()` on a timestamp, `money("VND")` on a number, `html()` on text. Entries format values as [columns](columns.md) do and name their options the same way, so a value looks alike in the list and on the record's own page. A value shows in the page's foreground color under a small, muted label, and a record without a value shows the entry's placeholder, or a dash.

## The infolist

Without an infolist, a resource's [View page](resources.md#the-view-page) shows each field of the form as its value (see [A View page without an infolist](#a-view-page-without-an-infolist)). Declaring `fn infolist` lays the page out with the infolist's entries instead, and the page then receives only the values that those entries show. At The Forge, colleagues read a post this way: its title as a headline, the author and the tags through their relations, the stage as a badge, and the article itself:

```rust
# use app::*;
use halogen::entries::{IconEntry, ImageEntry, Infolist, TextEntry};
use halogen::form::{Form, Section, TextInput};
use halogen::table::{FontFamily, FontWeight, Table, TextColumn, TextSize};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Post, PostPolicy, Stage, Tag, User, Visibility};

#[halogen::resource(model = Post, policy = PostPolicy, view = true, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title)
                .hidden_label()
                .size(TextSize::Large)
                .weight(FontWeight::SemiBold)
                .column_span_full(),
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
                .expandable_limited_list()
                .placeholder("No tags"),
            IconEntry::new(Post::published).boolean(),
            IconEntry::new(Post::visibility)
                .icons(Visibility::icons())
                .colors(Visibility::colors()),
            TextEntry::new(Post::excerpt)
                .line_clamp(3)
                .placeholder("No excerpt yet")
                .column_span_full(),
            TextEntry::new(Post::content)
                .html()
                .label("Article")
                .placeholder("Not written yet")
                .column_span_full(),
            // The `local` disk is private: the cover shows by a signed URL that expires.
            ImageEntry::new(Post::cover)
                .alt("Cover")
                .disk("local")
                .placeholder("No cover")
                .column_span_full(),
            TextEntry::new(Post::slug).font_family(FontFamily::Mono).copyable(),
            Section::new("Publishing").schema((
                TextEntry::new(Post::published_at)
                    .since()
                    .date_time_tooltip()
                    .placeholder("Not published"),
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
| `TextEntry` | A column of any type | `badge`, `color`, `colors`, `labels`, `icon`, `icon_color`, `icon_position`, `prefix`, `suffix`, `limit`, `words`, `line_clamp`, `size`, `weight`, `font_family`, `without_wrap`, `copyable`; on a number, `numeric` and `money`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time`, `since`, `date_style`, `time_style`, the tooltips and `timezone`; on text, `markdown`, `html` and `separator`; on a list, `list`, `bulleted`, `limit_list` and `expandable_limited_list` |
| `TextEntry::relationship(Post::user, User::name)` | A column of the related record, or of each of the related records | Those of `TextEntry` |
| `TextEntry::state("word_count", \|post: &Post\| ..)` | A value that a closure computes from the record | Those of `TextEntry` |
| `IconEntry` | A column of any type, drawn as an icon | `icons`, `colors`, `labels`, `icon_only`, `size`, `wrap`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageEntry` | The URL or path of an image, a list of them, or an `Option` of one | `alt` or `decorative`, one of which is required; `circular`, `square`, `size`, `image_width`, `default_url`, `disk`, `visibility`; on a list, `stacked`, `limit`, `ring`, `overlap` and `wrap` |
| `ColorEntry` | A CSS color as text, a list of them, or an `Option` of either | `copyable`; on a list, `wrap` |
| `CodeEntry` | Code as text, or any JSON value | `language`, `copyable` |
| `KeyValueEntry` | A `Json<BTreeMap<String, String>>` column | `key_label`, `value_label` |
| `RepeatableEntry::relationship(Post::comments)` | The records of a relation to many | `schema`, `columns`, `grid`, `table`, `without_container`, `max_items_for_processing`, `without_max_items_for_processing` |
| `RepeatableEntry::new(Meetup::speakers)` | The items of a `Json<Vec<T>>` column | Those of `RepeatableEntry::relationship` |

A value that none of these shows the way you need is a [custom entry](plugins.md#custom-fields-columns-and-entries). Its Rust type names the component and types its props, and your asset module draws it, as a component of the panel's [renderer](renderers.md), which with `halogen-react` is a React component, or as a custom element, which needs no framework and runs under every renderer.

## Options of every entry

Whatever its kind, an entry takes these options:

- `label` replaces the label, which is otherwise the entry's name in sentence case. It takes plain words, or a key of the application's [catalog](panel.md#languages) for a label in the user's language. `hidden_label()` hides the label on screen but keeps it for screen readers, and `inline_label()` sets it beside the value instead of above it, in a label column of fixed width, so that the values of entries with inline labels line up.
- `placeholder` shows muted text where the record has no value, `helper_text` adds a line of help under the entry, and `tooltip` explains it on hover and focus.
- `alignment` aligns the value, while `column_span`, `column_span_full` and `column_start` position the entry in its grid.
- `hidden_on` and `visible_on` remove an entry, and its value along with it, from the pages they name, while `visible_to` and `visible` remove it for some users or records (see [Who sees an entry](#who-sees-an-entry)).
- `url(|record| ..)` turns the value into a link, and `open_url_in_new_tab()` opens it in another tab. Only a relative URL, or one with the `http`, `https`, `mailto` or `tel` scheme, becomes a link.
- `suffix_action::<A>()` and `suffix_url_action(..)` set an action after the value (see [Actions beside a value](#actions-beside-a-value)).

## Who sees an entry

Two options of an infolist's entries decide who sees them, and the server applies both before the page leaves it: an entry that a user may not see is absent from the page's schema, and its value from the record, so it never reaches the browser.

- `visible_to(ability)` shows the entry only to the users that a `#[policy]` method without a record allows, such as `PostPolicy::view_fee`.
- `visible(|record| ..)` shows it only on the records for which the closure is true.

The Forge pays its contributors a fee per post, which only the admins who pay them see. Every other member of staff reads the same View page without it:

```rust
# use app::*;
use halogen::entries::{Infolist, TextEntry};

use crate::models::{Post, PostPolicy};

/// The fee in a post's infolist, for the admins alone.
fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
    infolist.components((
        TextEntry::new(Post::title).column_span_full(),
        TextEntry::new(Post::fee)
            .money("VND")
            .placeholder("No fee")
            .visible_to(PostPolicy::view_fee),
    ))
}
# fn main() {}
```

Both options apply to an infolist's entries, on the View page and in a [View action's](actions.md) modal. A form that holds an entry with either of them fails the panel's boot, since the form's own rules decide who sees its fields.

## Actions beside a value

An entry can carry an action after its value, where the action belongs to that value rather than to the whole page:

- `suffix_action::<A>()` shows one of the resource's record actions. `A` is listed in the resource's `record_actions` or `view_header_actions`, or the View page fails with a `500` that names it. The action shows as the record offers it to the user, hidden or disabled as its `authorize`, `visible` and `disabled` say, and runs as the page's header runs it, with its confirmation, modal and form.
- `suffix_url_action(action)` shows a [URL action](actions.md), on the records that give it a URL that it may open.

A post's publishing date offers Publish while the post is a draft, and its canonical URL opens the partner's original:

```rust
# use app::*;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::Section;

use crate::admin::actions::{Publish, open_original};
use crate::models::Post;

/// A post's infolist, whose Publish is also one of the resource's record actions.
fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
    infolist.components((
        TextEntry::new(Post::canonical_url)
            .label("Canonical URL")
            .placeholder("Written here")
            .copyable()
            .suffix_url_action(open_original()),
        Section::new("Publishing").schema((TextEntry::new(Post::published_at)
            .since()
            .date_time_tooltip()
            .placeholder("Not published")
            .suffix_action::<Publish>(),)),
    ))
}
# fn main() {}
```

A published post's View page shows no Publish, as Publish's `visible` says, and a canonical URL with a scheme that the panel doesn't open shows no button. The action's key bindings stay with the page's header, so a shortcut never runs it twice.

## Text entries

A `TextEntry` formats its value as a [text column](columns.md#text-columns) does, with the same `badge`, `colors` and `labels`. A timestamp reads in the viewer's locale and in the [panel's time zone](panel.md#time-zones), or in the zone that `timezone("Asia/Ho_Chi_Minh")` names. A `civil::Date` or `civil::DateTime` holds a calendar date or a wall time with no zone attached, so it reads the same wherever the viewer is, and takes no `timezone`.

These options shape the text:

- **Type.** `size(TextSize::Large)`, `weight(FontWeight::SemiBold)` and `font_family(FontFamily::Mono)` set its size, weight and font, as a headline or a slug needs.
- **Length.** `limit(characters)` and `words(words)` cut it and show the rest on hover, `line_clamp(lines)` stops it after some lines, and `without_wrap()` keeps it on one line, cut at the entry's edge.
- **Dates.** `date_style(DateStyle::Long)` and `time_style(..)` set how long a date or a time is written. `date_tooltip()`, `date_time_tooltip()`, `time_tooltip()` and `since_tooltip()` show the moment another way on hover and focus, such as the full date under a `since()`.
- **Icons.** `icon` sets an icon before the value, `icon_color` colors it and `icon_position(IconPosition::After)` puts it after the value.
- **Lists.** A list reads as its items separated by commas; `list()` gives each item a line of its own, and `bulleted()` starts each of those lines with a bullet. `limit_list(5)` shows the first five items and how many more there are, and `expandable_limited_list()` adds a button that shows the others. `separator(",")` splits a text into a list at each comma.

`TextEntry::state` gives a name of its own to a value that a closure computes from the record, such as a post's word count. On a subscriber's page, the newsletter editions they receive are listed this way, and the confirmation reads as how long ago it was, with its date on hover:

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
                .since()
                .date_time_tooltip()
                .placeholder("Not yet"),
        ))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email).sortable().searchable(),))
    }
}
# fn main() {}
```

## Articles: Markdown and HTML

`markdown()` renders a text column as Markdown, and `html()` renders it as HTML, such as the content of a [rich editor](fields.md). The server renders the Markdown and sanitizes both with the rich editor's allow-list before the page receives them, so the page shows the article's headings, lists, links and images, while a `<script>`, an `onerror` attribute or a `javascript:` link that reached the database is gone before it reaches the browser. With the panel's [Content Security Policy](security.md), nothing in an article runs on the page.

The post's article in the infolist above is `TextEntry::new(Post::content).html()`. A comment written in Markdown reads as `TextEntry::new(Comment::body).markdown()`.

## Relationships and lists

Two entries follow a model's relations:

- `TextEntry::relationship(Post::user, User::name)` shows a column of the related record. Through a relation to many records, as in `TextEntry::relationship(Post::tags, Tag::handle)`, it shows that column of every related record as a list, which `limit_list` can shorten.
- `RepeatableEntry::relationship(Venue::meetups)` repeats the entries of its `schema` for each related record. `columns(2)` lays out the entries of each item in two columns, and `grid(2)` puts the items themselves side by side; without it they stack, each in a card, which `without_container()` leaves out. A repeatable entry processes no more than 1,000 related records, and when there are more, the View page fails with a `413` rather than show only part of them. `max_items_for_processing` sets another limit, and `without_max_items_for_processing` lifts it.

The View page loads each relation that its entries show in one query, through the resource of the related model, which is also where a relationship select or filter takes its options from. A related record therefore shows only when it is within that resource's [`query` scope](resources.md#scoping-the-records), and only to a user whom that resource's policy allows to `view_any`; otherwise the entry shows its placeholder. A related model with no resource in the panel shows all of its records. The Forge's moderators have no staff list, for instance, so a post's View page shows them its tags and comments but not its author.

A venue's page sets out its details and the meetups it hosts. Its address and capacity sit beside their labels:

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

## Lists in a JSON column

`RepeatableEntry::new(column)` repeats its `schema` for each item of a `Json<Vec<T>>` column, or an `Option` of one, such as the list that a [`Repeater`](fields.md#lists-and-blocks) writes. Its entries name the fields of the item type, as in `TextEntry::new(Speaker::name)`, which `halogen::columns!(Speaker);` gives typed columns. The page receives the fields that the entries show and no other, so a speaker's email that no entry names stays on the server.

`table([..])` shows the items as the rows of a table, with one `TableColumn` for each component of the schema, in order. A column takes `hidden_header_label()`, which keeps its header for screen readers alone, `wrap_header()`, `alignment(..)` and `width("6rem")`. A meetup's guest speakers read as its running order:

```rust
# use app::*;
use halogen::entries::{IconEntry, Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::schema::Alignment;
use halogen::table::FontWeight;

use crate::models::{Meetup, Speaker};

/// The speakers of a meetup's infolist, as the rows of its running order.
fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
    infolist.components((RepeatableEntry::new(Meetup::speakers)
        .label("Speakers")
        .placeholder("No guest speakers")
        .schema((
            TextEntry::new(Speaker::name).weight(FontWeight::Medium),
            TextEntry::new(Speaker::topic),
            TextEntry::new(Speaker::minutes).suffix(" min"),
            IconEntry::new(Speaker::keynote)
                .boolean()
                .labels([(true, "Keynote"), (false, "Talk")])
                .icon_only(),
        ))
        .table([
            TableColumn::new("Speaker"),
            TableColumn::new("Topic"),
            TableColumn::new("Slot").alignment(Alignment::End).width("6rem"),
            TableColumn::new("Keynote")
                .hidden_header_label()
                .alignment(Alignment::Center)
                .width("4rem"),
        ])
        .column_span_full(),))
}
# fn main() {}
```

A table whose columns don't match the schema, one for one, fails the panel's boot, so call `table` after `schema`.

## Icons, images and maps

`IconEntry` and `ImageEntry` show a value the way an [icon or image column](columns.md#icon-and-image-columns) does and take the same options:

- An `IconEntry`'s `labels`, such as `Status::options()` or `[(true, "Streamed")]`, name each value's icon. The label shows beside the icon, or with `icon_only()` on hover and focus of it, and assistive technology reads it either way. `size(IconSize::Medium)` sets the icon's size, which is large by default.
- An `ImageEntry` requires either `alt` or `decorative`. `square()` and `circular()` crop its images, `size` and `image_width` set their height and width, and a stacked list takes `ring` and `overlap`. A file on a private disk shows through a signed URL that expires after 30 minutes.

Anything that no entry shows is a [custom entry](plugins.md#custom-fields-columns-and-entries). At The Forge, a venue's place on a static map is one: a React component of the application's own, which `halogen-react` draws. Written as a custom element instead, the same entry would draw under any [renderer](renderers.md).

## Colors and code

A `ColorEntry` shows a CSS color, such as a category's `#2563eb`, as a swatch beside its value, which names the color to everyone who can't tell the swatch apart, and `copyable()` adds a button that copies it. A list of colors shows a swatch for each, which `wrap()` lets run onto more lines.

A `CodeEntry` shows code in the panel's monospace font, highlighted in its `language(Language::Json)`: a text column's text as it is, and a JSON column's value indented. The highlighter loads with the first View page that shows code, so a panel that never shows any never downloads it.

## Sections and lazy loading

An infolist groups its entries with the layouts of a form, `Section`, `Grid`, `Fieldset`, `Group` and `Tabs` (see [Layouts](fields.md#layouts)). A layout left with no entry that the user may see, through `visible_to` or `visible`, is left out as well. `Section::lazy()` holds back a section's entries until the section scrolls into view, rather than loading them with the record, so a post's comments never slow down the post's page. A lazy section nested in another one holds back its own entries in the same way.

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

## A View page without an infolist

A resource without an infolist, such as The Forge's comments, shows its form on the View page, each field as the value that an entry would show, under the field's label:

- a text input's or a text area's text, which keeps its read-only text box for assistive technology;
- the label of the option that a select, a radio, toggle buttons or a checkbox list chose, or of the related records that a relationship select chose;
- a toggle's or a checkbox's yes or no, a tag list as badges, and a date or a time in the viewer's locale and in the field's time zone;
- a color picker's swatch, a code editor's code, a key-value field's table, and a Markdown or rich editor's content, rendered and sanitized in the browser.

The page shows no hint, placeholder, toolbar or other control, and a field without a value shows a dash. A few fields keep their read-only control, because a value alone would lose what they show: a file upload, a repeater, a builder, a slider, a rich editor that stores JSON, and a field with prefix or suffix actions, such as a copy button. The same holds in the modal of a `ViewAction` with `in_modal()`, as a category's color reads as its swatch.

## Entries in forms

Some entries can also stand among a form's fields, to show read-only information next to them: a `TextEntry` or an `IconEntry` of a column, a `TextEntry::state` computed from the record, a `ColorEntry`, a `CodeEntry`, a `KeyValueEntry`, and a [custom entry](plugins.md#custom-fields-columns-and-entries). The form neither validates nor writes them, and each needs a name that no field of the form already uses. Since there is no record yet on the create page, `hidden_on(Operation::Create)` keeps them off it.

Relationship, repeatable and image entries depend on what the View page loads along with the record, so they belong in an infolist only; a form that contains one fails to compile. `visible_to`, `visible` and the suffix actions belong to an infolist too, and a form that holds an entry with one of them fails the panel's boot.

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
