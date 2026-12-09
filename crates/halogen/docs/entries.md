# Entries

- [Introduction](#introduction)
- [The infolist](#the-infolist)
- [Available entries](#available-entries)
- [Options of every entry](#options-of-every-entry)
- [Text entries](#text-entries)
- [Articles: Markdown and HTML](#articles-markdown-and-html)
- [Icons, images and maps](#icons-images-and-maps)
- [Colors and code](#colors-and-code)
- [Relationships and lists](#relationships-and-lists)
- [Lists in a JSON column](#lists-in-a-json-column)
- [Sections and lazy loading](#sections-and-lazy-loading)
- [Who sees an entry](#who-sees-an-entry)
- [Actions beside a value](#actions-beside-a-value)
- [A View page without an infolist](#a-view-page-without-an-infolist)
- [Entries in forms](#entries-in-forms)

## Introduction

Where a field edits one value of a record, an entry only displays it. Entries make up a resource's `infolist`, which lays out the record's View page, and a few of them can also sit among the fields of a [form](fields.md).

Each entry is tied to a typed column of the model, `Post::title` for example, just as a field is, and its options compile only for the column types they suit: `date_time()` for a timestamp, `money("VND")` for a number, `html()` for text. Entries share their formatting and their option names with [columns](columns.md), so a value reads the same on the list as on the record's own page. Every value appears in the page's foreground color beneath a small, muted label, and a record that lacks the value shows the entry's placeholder in its place, or a dash when there is none.

## The infolist

A resource that declares no infolist shows its form's fields as values on its [View page](resources.md#the-view-page) (see [A View page without an infolist](#a-view-page-without-an-infolist)). Declaring `fn infolist` hands the page to the infolist's entries, and the page then receives the values of those entries and nothing else. At The Forge, colleagues read a post that way: the title as a headline, the author and tags fetched through their relations, the stage as a badge, and the article in full:

```rust,standalone_crate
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

An infolist arranges its entries on a two-column grid, as a form does. `infolist.columns(..)` sets another number of columns, and `column_span_full()` lets an entry fill a whole row.

The stage's badge and the visibility's icon both come from their enums. An enum that derives `halogen::HasOptions` lists its labels through `Stage::options()`, and one that derives `HasColor` or `HasIcon` lists its colors and icons through `Stage::colors()` and `Visibility::icons()` (see [Choices](fields.md#choices)). The enum thereby settles how its values look in the form, on the list and on the View page alike.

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

An entry over a JSON column, `laravel::db::Json`, such as `KeyValueEntry` or `RepeatableEntry::new`, needs Halogen's [`database` feature](installation.md#cargo-features), since laravel-rust builds that type only beside the application's driver.

For a value that none of these entries presents as you need, write a [custom entry](plugins.md#custom-fields-columns-and-entries). Its Rust type names a component and types the props that the component receives, and the application's asset module draws it: either as a component of the panel's [renderer](renderers.md), a React component when the renderer is `halogen-react`, or as a custom element, which depends on no framework and therefore draws under any renderer.

## Options of every entry

Entries of every kind accept the following:

- `label` overrides the label, which defaults to the entry's name in sentence case, with plain words or with a key of the application's [catalog](panel.md#languages) that reads in the user's language. `hidden_label()` takes the label off the screen while screen readers still announce it, and `inline_label()` moves it to the left of the value, into a label column of fixed width that keeps the values of every inline-labelled entry aligned.
- `placeholder` puts muted text where the record holds no value, `helper_text` adds a hint beneath the entry, and `tooltip` explains the value when it is hovered or focused.
- `alignment` places the value within the entry, at its start unless told otherwise, and `column_span`, `column_span_full` and `column_start` place the entry within its grid.
- `hidden_on` and `visible_on` take the entry, value and all, off the pages that they name, and `visible_to` and `visible` take it away from some users or some records (see [Who sees an entry](#who-sees-an-entry)).
- `url(|record| ..)` links the value to the URL that the closure returns, and `open_url_in_new_tab()` opens that link in another tab. A URL becomes a link only when it is relative or uses the `http`, `https`, `mailto` or `tel` scheme.
- An action can follow the value, through `suffix_action::<A>()` or `suffix_url_action(..)` (see [Actions beside a value](#actions-beside-a-value)).

## Text entries

A `TextEntry` presents its value the way a [text column](columns.md#text-columns) does, including `badge`, `colors` and `labels`. Timestamps appear in the viewer's locale and the [panel's time zone](panel.md#time-zones), unless `timezone("Asia/Ho_Chi_Minh")` names another zone, as a meetup's View page does to give its times on Hanoi time, wherever the reader is. A `civil::Date` or `civil::DateTime` is a calendar date or a wall time with no zone, which reads alike for every viewer and so accepts no `timezone`.

Five groups of options shape the text:

- **Type.** `size(TextSize::Large)`, `weight(FontWeight::SemiBold)` and `font_family(FontFamily::Mono)` change the text's size, weight and typeface, for a headline or a slug. The size is the panel's small text unless set.
- **Length.** `limit(characters)` and `words(words)` shorten the text and reveal the rest on hover, `line_clamp(lines)` caps it at a number of lines, and `without_wrap()` holds it to a single line that ends at the entry's edge.
- **Dates.** `date_style(DateStyle::Long)` and `time_style(..)` choose how fully a date or a time is spelled out. `date_tooltip()`, `date_time_tooltip()`, `time_tooltip()` and `since_tooltip()` give the moment in a second form on hover and focus, such as the full date behind a `since()`.
- **Icons.** `icon` places an icon before the value, `icon_color` colors it where it is otherwise muted, and `icon_position(IconPosition::After)` moves it behind the value.
- **Lists.** The items of a list are separated by commas, unless `list()` sets each on its own line or `bulleted()` sets each on its own line after a bullet. `limit_list(5)` stops after five items and says how many remain, `expandable_limited_list()` adds a button that brings them in, and `separator(",")` cuts a text into a list at every comma.

`TextEntry::state` names a value that a closure works out from the record, such as the number of words in a post. A subscriber's View page lists the newsletter editions that they receive this way, and gives their confirmation as how long ago it happened, with the date on hover:

```rust,standalone_crate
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

`markdown()` treats a text column as Markdown and `html()` as HTML, such as a [rich editor's](fields.md) content. In both cases the server does the work before the page gets anything: it renders the Markdown, then cleans the result with the rich editor's allow-list. The page keeps an article's headings, lists, links and images, while any `<script>`, `onerror` attribute or `javascript:` link that made its way into the database is stripped before it can reach the browser. Under the panel's [Content Security Policy](security.md), nothing inside an article can run.

In the post's infolist at the top of this page, the article is `TextEntry::new(Post::content).html()`; a reader's comment, written in Markdown, would read through `TextEntry::new(Comment::body).markdown()`.

## Icons, images and maps

An `IconEntry` or an `ImageEntry` draws its value as the matching [icon or image column](columns.md#icon-and-image-columns) would, and its options follow that column's:

- An `IconEntry`'s `labels`, such as `Status::options()` or `[(true, "Streamed")]`, give each value's icon a name. The name appears next to the icon, or with `icon_only()` on hover and focus of the icon, and assistive technology announces it in both cases. A boolean's icons are named Yes and No. `size(IconSize::Medium)` sets the icon's size, which is `Large` when unset, and `wrap()` lets the icons of a list run onto more lines.
- An `ImageEntry` must have either `alt` or `decorative`. `square()` and `circular()` crop its images, `size` sets their height in pixels, 128 unless set, and `image_width` their width, without which they keep their proportions. A stacked list accepts `ring` and `overlap`, and `wrap()` lets a list run onto more lines. Files on a private disk arrive through signed URLs that lapse after 30 minutes.

What no entry can show calls for a [custom entry](plugins.md#custom-fields-columns-and-entries). The Forge draws a venue's place on a static map with one, a React component of its own that `halogen-react` renders. Built as a custom element, the same entry would render under any [renderer](renderers.md).

## Colors and code

`ColorEntry` presents a CSS color, such as a category's `#2563eb`, as a swatch next to its text, so the color has a name for anyone who can't tell swatches apart, and `copyable()` adds a button to copy it. For a list of colors there is one swatch per color, and `wrap()` lets them spill onto further lines.

`CodeEntry` presents code in the panel's monospace font, highlighted as the `language(Language::Json)` it names, or as plain text without one: a text column's text exactly as stored, a JSON column's value indented. `copyable()` adds a button that copies the code. The highlighter downloads with the first View page that shows code, so a panel that never shows any never fetches it.

## Relationships and lists

Two entries read through a model's relations:

- `TextEntry::relationship(Post::user, User::name)` shows a column of the related record. Through a relation to many, as `TextEntry::relationship(Post::tags, Tag::handle)`, it lists that column for each related record, and `limit_list` can cut the list short.
- `RepeatableEntry::relationship(Venue::meetups)` repeats the entries of its `schema` once per related record. `columns(2)` arranges each item's entries in two columns, and `grid(2)` arranges the items themselves two to a row; otherwise the items stack, each inside a card, which `without_container()` drops. At most 1,000 related records are processed, and with more the View page answers with a `413` rather than show a part of them. `max_items_for_processing` moves that limit, and `without_max_items_for_processing` removes it.

The View page fetches each relation that its entries show in a single query, through the resource of the related model, the same resource that a relationship select or filter draws its options from. A related record therefore appears only when it falls inside that resource's [`query` scope](resources.md#scoping-the-records), and only for a user whom that resource's policy lets `view_any`; anyone else sees the entry's placeholder. A related model without a resource in the panel shows all of its records. The Forge's moderators, for instance, have no staff list, so a post's View page shows them its tags and comments but not its author.

A venue's View page lays out the venue's details and the meetups it hosts, with the address and the capacity set beside their labels:

```rust,standalone_crate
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

`KeyValueEntry` displays a JSON map of text as a two-column table of keys and values, headed "Key" and "Value" until `key_label` and `value_label` name them otherwise. It is the read-only counterpart of the [`KeyValue`](fields.md#lists-and-blocks) field.

## Lists in a JSON column

`RepeatableEntry::new(column)` repeats its `schema` once for each item of a `Json<Vec<T>>` column, or of an `Option` of one, such as the list that a [`Repeater`](fields.md#lists-and-blocks) saves. The entries inside name fields of the item type, as `TextEntry::new(Speaker::name)` does, once `halogen::columns!(Speaker);` has given that type typed columns. Only the fields that the entries name reach the page, so a speaker's email address that no entry shows never leaves the server.

`table([..])` turns the items into the rows of a table, with a `TableColumn` heading each component of the schema, in the same order. A column accepts `hidden_header_label()`, which leaves its header to screen readers alone, `wrap_header()`, `alignment(..)` and `width("6rem")`. A meetup's guest speakers read as its running order this way:

```rust,standalone_crate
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

The panel fails to boot when the table's columns don't pair off one for one with the schema's components, which is why `table` comes after `schema`.

## Sections and lazy loading

An infolist arranges its entries with the same layouts as a form: `Section`, `Grid`, `Fieldset`, `Group` and `Tabs` (see [Layouts](fields.md#layouts)). When `visible_to` or `visible` leaves a layout with no entry for the user to see, the layout goes too. `Section::lazy()` defers a section's entries until the section scrolls into view, instead of loading them with the record, so a post's comments never slow its page down. A lazy section inside another one defers its own entries in turn.

```rust,standalone_crate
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

## Who sees an entry

Two options of an infolist's entries choose who sees them, and the server applies both before the page leaves it: an entry withheld from a user is missing from the page's schema, and its value from the record, so the browser never receives it.

- `visible_to(ability)` asks a `#[policy]` method without a record, such as `PostPolicy::view_fee`, and shows the entry only to the users it allows.
- `visible(|record| ..)` keeps it for the records on which the closure returns true.

Each post earns its contributor a fee. At The Forge only the admins, who pay it, see the fee on a post's View page, and every other member of staff opens the same page without it:

```rust,standalone_crate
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

Both options work on an infolist's entries, whether on the View page or in the modal of a [View action](actions.md). A form that holds an entry with either of them fails the panel's boot, because a form's own rules decide who sees its fields.

## Actions beside a value

Some actions belong to one value rather than to the whole page, and an entry can carry such an action right after its value:

- `suffix_action::<A>()` places one of the resource's record actions there. `A` must appear in the resource's `record_actions` or `view_header_actions`, or the View page fails with a `500` that names it. The action appears as the record offers it to the user, hidden or disabled according to its `authorize`, `visible` and `disabled`, and runs as it would from the page's header, with its confirmation, modal and form.
- `suffix_url_action(action)` takes a [URL action](actions.md) instead, which appears only on the records that supply it with a URL it may open.

A draft post offers Publish beside its publishing date, and its canonical URL opens the syndication partner's original:

```rust,standalone_crate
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

Once the post is published, its View page has no Publish, as Publish's `visible` decides, and a canonical URL whose scheme the panel won't open gets no button. The action's key bindings remain with the page's header, so one shortcut never runs it twice.

## A View page without an infolist

When a resource has no infolist, as The Forge's comments have none, its View page shows the form, with each field under its label presented as the value that an entry would display:

- for a text input or a text area, its text, which still sits in a read-only text box for assistive technology;
- for a select, a radio, toggle buttons or a checkbox list, the label of the chosen option, and for a relationship select, the labels of the chosen records;
- yes or no for a toggle or a checkbox, badges for a tag list, and dates and times in the viewer's locale and the field's time zone;
- a swatch for a color picker, the code of a code editor, a table for a key-value field, and the content of a Markdown or rich editor, rendered and sanitized in the browser.

No hint, placeholder, toolbar or other control appears, and a field without a value shows a dash. A few fields keep their read-only control, since a bare value would lose what they show: a file upload, a repeater, a builder, a slider, a rich editor that stores JSON, and any field with prefix or suffix actions, such as a copy button. The modal of a `ViewAction` with `in_modal()` behaves the same, which is how a category's color appears as a swatch there.

## Entries in forms

A form can hold some entries among its fields, to set read-only information beside them: a `TextEntry` or an `IconEntry` of a column, a `TextEntry::state` worked out from the record, a `ColorEntry`, a `CodeEntry`, a `KeyValueEntry`, and a [custom entry](plugins.md#custom-fields-columns-and-entries). The form never validates or saves them, and each needs a name that none of the form's fields already has. The create page has no record yet, so `hidden_on(Operation::Create)` leaves them out of it, and `visible_on(Operation::View)` keeps one for the View page alone, as The Forge's staff form does with the date on which a member's email was verified.

Relationship, repeatable and image entries rely on what the View page loads with the record, so only an infolist can hold them, and a form that contains one doesn't compile. `visible_to`, `visible` and the suffix actions are an infolist's alone too, and a form that holds an entry with any of them fails the panel's boot.

A post's edit page shows, among its fields, when the post was created and how many words it has:

```rust,standalone_crate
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
