# Fields

- [Introduction](#introduction)
- [Available fields](#available-fields)
- [Options of every field](#options-of-every-field)
- [Text](#text)
- [Choices](#choices)
- [Relationships](#relationships)
- [Dates and times](#dates-and-times)
- [Files and rich content](#files-and-rich-content)
- [Lists and blocks](#lists-and-blocks)
- [Validation](#validation)
- [Who sees and changes a field](#who-sees-and-changes-a-field)
- [Conditions](#conditions)
- [Derived and transformed values](#derived-and-transformed-values)
- [Live fields](#live-fields)
- [Layouts](#layouts)

## Introduction

A resource's `form` lays out the fields of its create and edit pages, and its View page shows them read-only unless the resource has an [infolist](entries.md). Every field takes a typed column, such as `Post::title`, never a string, and accepts only the column types it can edit: `Toggle::new(Post::title)` doesn't compile, and the error's note names the fields that fit.

The server is the source of truth for what a form writes. Each field adds its rules to the server's validation, and hints to the browser's, which only spares the user a round trip. It decodes its input as its column's type, so a value of another type is a field error rather than a write, and the resource writes it through the model's setter, so the model's hooks and events run. A column of a type of your own works with the fields that write any column, such as `Select` and `Hidden`, once its type implements `halogen::form::FormValue`, which decodes its JSON input.

A create must give a value to every column that the model requires: one that is neither an `Option` nor `#[default]`, nor the key or a timestamp. Each field of such a column is required on create or has a `default`, which the panel checks when it boots.

The same fields build an [action's modal](actions.md#modals-and-input), a [schema page](panel.md#schema-pages) and the [dashboard's filters](panel.md#dashboard-filters), bound to the typed keys of a struct that derives `halogen::Input` rather than to a model's columns.

## Available fields

| Field | Column types | Options of its own |
|---|---|---|
| `TextInput` | `String`, an integer, a float, a `Decimal`, an IP address, `PasswordHash`, or an `Option` of one | `email`, `password`, `revealable`, `tel`, `url`, `numeric`, `integer`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`, `default`; on a number or a `Decimal`, `min_value`, `max_value`, `step`, `multiple_of`, `gt`, `gte`, `lt`, `lte`; the [text rules](#validation) |
| `TextInput::virtual_field("password_confirmation")` | None: the form validates it and never writes it | as `TextInput` on a `String` |
| `Textarea` | `String`, `Option<String>` | `rows`, `autosize`, `default`, the text rules |
| `Select` | Any column a form writes: text, a number, `bool`, an enum, or a list such as `Json<Vec<String>>` | `options`, `option_groups`, `enum_options`, `disable_option_when`, `options_from`, `default`, `default_for`, `searchable`; on a list, `multiple`, `min_items`, `max_items`, `max_items_for_processing`; on a `bool`, `boolean` |
| `Select::relationship(Post::user_id, User::name)` | A foreign key, of the related model's key type | `searchable`, `preload`, `modify_query`, `searchable_columns`, `option_label`, `ignore_record` |
| `Select::belongs_to_many(Post::tags, Tag::name)` | None: a `#[belongs_to_many]` relation | as `Select::relationship`, and `min_items`, `max_items`, `max_items_for_processing` |
| `CheckboxList` | A list | `options`, `enum_options`, `default`, `columns`, `bulk_toggleable`, `max_items_for_processing` |
| `CheckboxList::belongs_to_many(User::categories, Category::name)` | None: a `#[belongs_to_many]` relation | `columns`, `bulk_toggleable`, `max_items_for_processing` |
| `Radio` | Any column a form writes, except a list | `options`, `enum_options`, `descriptions`, `inline`, `default`; on a `bool`, `boolean` |
| `ToggleButtons` | Any column a form writes | `options`, `colors`, `icons`, `grouped`, `default`; on a list, `multiple`; on a `bool`, `boolean` |
| `Toggle` | `bool` | `on_icon`, `off_icon`, `on_color`, `off_color`, `inline`, `default` |
| `Checkbox` | `bool` | `accepted`, `declined`, `default` |
| `DateTimePicker` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | `without_time`, `without_seconds`, `timezone`, `min_date`, `max_date`, `after`, `after_or_equal`, `before`, `before_or_equal`, `prefix_icon`, `suffix_icon`, `default` |
| `DatePicker` | As `DateTimePicker`, which it is without the time | As `DateTimePicker` |
| `TimePicker` | `civil::Time`, `Option<civil::Time>` | `without_seconds`, `default` |
| `ColorPicker` | `String`, `Option<String>` | `default` |
| `Hidden` | Any column a form writes | `default` |
| `FileUpload` | A path, a `String`, or a list of them, or an `Option` of one | `disk`, `directory`, `visibility`, `image`, `accepted_file_types`, `max_size_kb`; on a list, `reorderable` |
| `RichEditor` | HTML in a `String`, or TipTap JSON in a `Json<Value>`, or an `Option` of one | `toolbar_buttons`, `disable_toolbar_buttons`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_visibility`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` |
| `MarkdownEditor` | `String`, `Option<String>` | `toolbar_buttons`, `disable_toolbar_buttons`, `default`, the text rules |
| `TagsInput` | A list of text, or with `TagsInput::separated(column, ",")` a `String` | `suggestions`, `max_items_for_processing` |
| `KeyValue` | `Json<BTreeMap<String, String>>`, or an `Option` of one | `key_label`, `value_label`, `key_placeholder`, `value_placeholder` |
| `Repeater` | A `Json<Vec<T>>` of a struct that derives `halogen::Input`, or an `Option` of one | `schema`, `item_label`, `add_action_label`, `min_items`, `max_items`, `cloneable`, `collapsible`, `collapsed`, `without_reordering`, `without_adding`, `without_deleting`, `max_items_for_processing`, `without_max_items_for_processing` |
| `Repeater::has_many(Meetup::agenda_items)` | None: a `#[has_many]` relation | as `Repeater`, and `order_column` |
| `Builder` | A `Json<Vec<E>>` of an enum that derives `halogen::Blocks`, or an `Option` of one | `block`, and the options of `Repeater` but `schema` and `item_label` |

A field of your own, whose control is your React, is a [custom field](plugins.md#custom-fields-columns-and-entries). An [entry](entries.md#entries-in-forms) in a form shows a value it doesn't write.

## Options of every field

Every field has `label`, which defaults to its column's name, so `published_at` reads "Published at", and takes words or a key of the application's [catalog](panel.md#languages), `placeholder`, `helper_text`, which shows below the field, `hint` and `hint_icon`, which show beside its label, `hidden_label`, which screen readers still read, `autofocus`, and the grid options `column_span(2)`, `column_span_full()` and `column_start(2)`. Every field takes the [validation](#validation) rules that aren't about text, numbers or dates, the access options of [Who sees and changes a field](#who-sees-and-changes-a-field), the [conditions](#conditions), the [transforms](#derived-and-transformed-values) and the [live options](#live-fields). `default`, the value that the create page starts with and that a create writes when the input leaves the field out, belongs to the fields that the table above lists it for.

## Text

`TextInput` is a text input, or with `email`, `password`, `tel` or `url` an input of that kind, whose format the server checks too. On a text column, `numeric()` and `integer()` require a number and keep it as typed.

On a number column the input asks for a number, and on a column of any Rust integer type, from `i8` to `u64` and `usize`, a whole one. Its bounds are written in the column's number type: `min_value(1)` on an `i32` column, `min_value(0.5)` on an `f64` one. `multiple_of` checks a step on the server, while `step` only sets the browser's arrows, and `gt`, `gte`, `lt` and `lte` compare the number with another number field's. A JavaScript number holds integers exactly up to 2<sup>53</sup>, so an integer past that, such as a large `u64` key, reaches the browser as its text, and every field and filter reads it back in either form.

A `laravel::numeric::Decimal` column, such as a price, asks for text that reads as a number and sends the digits as typed, so that no float rounds them on the way. Its value travels as text, such as `"19.99"`, its bounds and step are written as `f64`, as in `min_value(0.01)`, and a column shows it in a currency with [`money("EUR")`](columns.md#text-columns). An `IpAddr` column requires an IP address of either version, and an `Ipv4Addr` or `Ipv6Addr` column one of its own, with nothing to add.

`password()` masks the input and never fills it with the record's value, as a `PasswordHash` column always is: a blank password isn't written, so leaving it empty on the edit page keeps the current one. `revealable()` adds a button that shows what was typed. `revealable` needs `password()`, and the number options a number or `Decimal` column, or the code doesn't compile. The Forge's venues use most of these:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Venue, VenuePolicy};

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.columns(2).components((
            TextInput::new(Venue::name).required().max_length(255),
            TextInput::new(Venue::capacity).required().min_value(1).suffix("seats"),
            // Vietnamese postcodes are six digits.
            TextInput::new(Venue::postal_code).integer().length(6),
            // The Forge runs meetups in three countries.
            TextInput::new(Venue::country_code)
                .label("Country")
                .required()
                .alpha()
                .length(2)
                .one_of(["VN", "SG", "TH"]),
            TextInput::new(Venue::phone).tel().max_length(30),
            TextInput::new(Venue::website).url().prefix_icon(Icon::Globe).max_length(255),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name).sortable().searchable(),))
    }
}
# fn main() {}
```

`Textarea` is several lines of text, with `rows(3)` and `autosize()`, which grows it as the user types. `TextInput`, `Textarea` and `MarkdownEditor` take the text rules of [Validation](#validation).

## Choices

`Select`, `Radio`, `CheckboxList` and `ToggleButtons` offer options, and the server allows only their values. An option whose value doesn't fit the column's type panics as the panel builds the form, so a typo fails the boot. A column of an enum that derives `halogen::HasLabel` and `halogen::HasOptions` offers each of its variants with `enum_options()`, labelled by its `#[label("..")]` or else its name in sentence case, and written by its serde name. The enum can also give each variant a `halogen::Color` with `#[derive(halogen::HasColor)]` and `#[color(..)]`, a `halogen::Icon` with `HasIcon` and `#[icon(..)]`, and a description with `HasDescription` and `#[description("..")]`:

```rust
use serde::{Deserialize, Serialize};

/// Where a post is in the editorial workflow, before it's published.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[color(Gray)]
    #[icon(Lightbulb)]
    Pitch,
    #[color(Gray)]
    #[icon(PencilLine)]
    Draft,
    #[color(Warning)]
    #[icon(ScanEye)]
    InReview,
    #[label("Ready to publish")]
    #[color(Success)]
    #[icon(CircleCheck)]
    Ready,
}
# fn main() {}
```

`Stage::options()` gives the variants with their labels, for `ToggleButtons::options`, a column's `labels` or a filter's `options`. Every variant of an enum that derives `HasColor` or `HasIcon` names its color and its icon, while a variant without a `#[description]` has none. `Stage::colors()`, `Stage::icons()` and `Visibility::descriptions()` list them in the variants' order, for the `colors` and `icons` of toggle buttons, badges and icons, and a radio's `descriptions`, so that a post's stage looks the same on its form's buttons, in the list and on its View page. A builder takes the list rather than reading the enum's traits itself, since Rust has no specialization to tell an enum that derives them from one that doesn't.

On a `bool` column, `boolean()` offers "Yes" and "No". `option_groups` puts options under headings, `disable_option_when` shows some without letting a user, or a write, choose them, and on a list column `multiple()` chooses several, bounded by `min_items` and `max_items`. A write that sends a multiple select, a checkbox list or a tags input more than 500 values is a `422` on the field before any value is read; `max_items_for_processing` changes that cap and `without_max_items_for_processing()` lifts it. A meetup's form chooses its kind, level and languages:

```rust
# use app::*;
use halogen::form::{CheckboxList, Form, Select, ToggleButtons};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Level, Meetup, MeetupKind, MeetupPolicy};

const LANGUAGES: [(&str, &str); 3] = [("vi", "Vietnamese"), ("en", "English"), ("ja", "Japanese")];

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            ToggleButtons::new(Meetup::kind)
                .options(MeetupKind::options())
                .icons(MeetupKind::icons())
                .colors(MeetupKind::colors())
                .default(MeetupKind::Talk)
                .grouped(),
            // Masterclasses are by invitation: the form shows the level but can't choose it.
            Select::new(Meetup::level)
                .options([(Level::Open, "Open to all")])
                .option_groups([
                    ("Hands-on", vec![(Level::Beginner, "Beginner"), (Level::Intermediate, "Intermediate")]),
                    ("Deep dives", vec![(Level::Advanced, "Advanced"), (Level::Masterclass, "Masterclass")]),
                ])
                .disable_option_when(|level| level == "masterclass"),
            Select::new(Meetup::languages)
                .options(LANGUAGES)
                .multiple()
                .searchable()
                .min_items(1)
                .max_items(3)
                .default(["vi"]),
            CheckboxList::new(Meetup::audiences).enum_options().columns(2).bulk_toggleable(),
            Select::new(Meetup::paid).boolean().label("Paid entry").default(false),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}
# fn main() {}
```

`Radio::descriptions` explains each option below it, and `inline()` lays the options in a row. `ToggleButtons` shows the options as buttons, with `icons`, `colors` and `grouped()`. `Toggle` switches a `bool`, with `on_icon`, `off_icon`, `on_color` and `off_color`, and `Checkbox` checks one, which `accepted()` requires to be checked and `declined()` unchecked.

`options_from(Post::category_id, subcategories)` loads a select's options from an async function of another field's value, as a post's subcategory follows its category, and `options_from((Booking::venue_id, Booking::floor), rooms)` from a function of a tuple of up to four fields' values, such as `|(venue, floor): (i64, i32)| async move { .. }`. The function runs on the server, so it may query the database, and while a parent has no value there are no options and it isn't called. The page loads the options again a moment after a parent's value changes, which drops a choice that the options of the changed values don't include, and a write may choose only among the options of the values it writes.

## Relationships

`Select::relationship(Post::user_id, User::name)` chooses a related record for a foreign key, labelled by the related model's text column. The column holds the related model's key, or an `Option` of it, so a column of another type, such as `Post::title`, doesn't compile. In a resource's form, the panel fails to boot when no `#[belongs_to]` relation of the model holds its key in the column; an action's input, which has no relations, chooses a record for any column of the key's type.

The options come from the panel's resource of the related model, which the panel fails to boot without: only the records of that resource's `query` scope, and only for a user whom its `view_any` allows. A write that chooses any other record is a field error. `Select::belongs_to_many(Post::tags, Tag::name)` and `CheckboxList::belongs_to_many(User::categories, Category::name)` choose several records of a `#[belongs_to_many]` relation, which the save syncs in its transaction; the checkbox list shows the first 50 records by title. Their writes take the 500-value cap of the other list inputs, drop repeated keys, and check the added keys with one query.

```rust
# use app::*;
use halogen::form::{Form, Operation, Select, TextInput, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Post, PostPolicy, Tag, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            // The author is set once, and a new post starts with its writer as the author.
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .required()
                .default_for(|user: &User| user.id)
                .hidden_on(Operation::Edit),
            TextInput::new(Post::title).required().max_length(255),
            Select::relationship(Post::category_id, Category::name).label("Category").preload(),
            Select::belongs_to_many(Post::tags, Tag::name),
            // Only verified staff review, found by name or email, and editors choose them.
            Select::relationship(Post::reviewer_id, User::name)
                .label("Reviewer")
                .editable_by(PostPolicy::assign_reviewer)
                .modify_query(|query, _user: &User| query.filter(User::email_verified_at.is_not_null()))
                .searchable_columns([User::name, User::email])
                .option_label(|reviewer: &User| format!("{} ({})", reviewer.name, reviewer.email))
                .visible_when(field(Post::stage).is_in(["in_review", "ready"])),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

A relationship select loads its first options when it opens, or with `preload()` as soon as it shows, as a magazine's few categories are, and searches the related records on the server as the user types, by its title column or by `searchable_columns`. `modify_query` narrows both the options and what a write may choose. `option_label` labels each option from its whole record, and `ignore_record()` leaves out the record being edited, as a category can't be its own parent. `default_for(|user: &User| user.id)` starts the create page with a value that depends on the user, as a post starts with its writer as the author.

## Dates and times

`DateTimePicker` reads and shows an instant in the [panel's time zone](panel.md#time-zones), names the zone beside its input, and stores the instant in UTC; `timezone("Asia/Ho_Chi_Minh")` gives one picker a zone of its own. On a `civil::DateTime` column it picks a wall time, a date and a time of day that no time zone shifts. On a `civil::Date` column, or as `DatePicker`, which is `DateTimePicker` with `without_time()`, it picks a day: a `Timestamp` column stores the day as its midnight UTC, and a `civil::DateTime` column as its midnight. A date or a wall time has no zone, so `timezone` on a `civil::Date` or `civil::DateTime` column panics as the panel builds the form.

`min_date` and `max_date` bound the days that the picker offers and the server accepts: an instant's day in the picker's zone, a wall time's own day, and for a picker without the time, the day it picked. `after`, `after_or_equal`, `before` and `before_or_equal` compare the date with another date field's on the server. `TimePicker` picks a time of day for a `civil::Time` column, and `without_seconds()` leaves out the seconds of either picker. The Forge's meetups run on Hanoi time, so an organiser who works from another zone still schedules them in Hanoi's:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{DateTimePicker, Form, Group};
use halogen::table::{Table, TextColumn};

use crate::models::{Meetup, MeetupPolicy};

/// Meetups run on Hanoi time, whatever the organiser's own zone.
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((Group::new().columns(2).schema((
            DateTimePicker::new(Meetup::starts_at)
                .required()
                .timezone(TIMEZONE)
                .without_seconds()
                .prefix_icon(Icon::Clock),
            DateTimePicker::new(Meetup::ends_at)
                .timezone(TIMEZONE)
                .without_seconds()
                .after(Meetup::starts_at),
            DateTimePicker::new(Meetup::registration_closes_at)
                .timezone(TIMEZONE)
                .without_seconds()
                .before_or_equal(Meetup::starts_at)
                .helper_text("Registration closes by the start."),
        )),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::starts_at).date_time().sortable(),))
    }
}
# fn main() {}
```

## Files and rich content

A `FileUpload` uploads each file as the user picks it, to `{panel}/uploads`, which validates it with the field's rules (`image`, `accepted_file_types`, `max_size_kb`) and keeps it on the panel's [files disk](panel.md#requests-and-writes) for a day. The form submits the upload's token, bound to the session, in the file's place. The save copies the file to the field's disk and directory in its transaction, and once it commits, deletes the upload and any file that the save took off the record. A save takes only those tokens, `null`, and the paths the record already holds: another record's path, or a forged token, is a `422`. The edit and View pages preview the files, those of a private disk through signed URLs that last 30 minutes. The disk named `public` is public and every other disk private, unless `visibility(FileVisibility::Public)` or `FileVisibility::Private` says otherwise. On a list column, a `FileUpload` takes several files, which `reorderable()` lets the user order.

A `RichEditor` is a TipTap editor that writes HTML to a text column, or TipTap's JSON document to a `Json<Value>` column. The server sanitizes every save against the elements, attributes and URL schemes that the editor writes, whatever the browser sends, so a `<script>`, an `onerror` attribute or a `javascript:` link never reaches the database. Its images upload as a `FileUpload`'s files do, images of up to 12 MB on the default disk unless its `file_attachments_*` options say otherwise. The content holds each image's path in `data-id`: the save rejects an ID that is neither an upload of the field nor an image the record already holds, and deletes the images that the save took out of the content.

A `MarkdownEditor` stores the Markdown as written, which may hold raw HTML, and sanitizes it only where it renders it: its preview renders it with marked and sanitizes the HTML with DOMPurify. Sanitize it wherever your application renders it too.

`toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])` sets an editor's toolbar in groups of buttons, and `disable_toolbar_buttons` takes some off the default toolbar; a `MarkdownEditor` takes `MarkdownEditorTool`s.

```rust
# use app::*;
use halogen::form::{Checkbox, FileUpload, Form, RichEditor, RichEditorTool, TextInput, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            // The title is the page's `h1`, and images stay on the private disk.
            RichEditor::new(Post::content)
                .disable_toolbar_buttons(&[RichEditorTool::H1])
                .file_attachments_disk("local")
                .file_attachments_directory("posts")
                .file_attachments_accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                .file_attachments_max_size_kb(4_096)
                .column_span_full(),
            // Covers are licensed: the `local` disk is private, and the previews are signed.
            FileUpload::new(Post::cover)
                .image()
                .disk("local")
                .directory("covers")
                .accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                .max_size_kb(2_048),
            Checkbox::new(Post::cover_licensed)
                .label("Licensed cover")
                .accepted()
                .visible_when(field(Post::cover).filled()),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

## Lists and blocks

A `Repeater` edits a list of items that each fill a form of their own, bound to a `Json<Vec<T>>` column of a struct that derives `halogen::Input`, whose typed keys, such as `Speaker::name`, the item form's fields take. The server validates each item with its form's rules, reading the item's own values in its conditions, and reports an item's errors under its path, such as `speakers.0.name`. An item form holds only fields that need nothing beyond the item: a `unique`, file, relationship or `options_from` field, a `visible_to`, `editable_by` or live one, or a has-many repeater fails the boot.

`Repeater::has_many(Meetup::agenda_items)` edits the records of a `#[has_many]` relation instead, which the save writes after the record, in its transaction and through the related model's setters: an item with a record's key updates it, any other item creates one, and the records that the save leaves out are deleted, unless the repeater is `without_deleting()`. The policy of the related model's resource authorizes each write, and a denial rolls back the whole save. `order_column` keeps the items' order in an integer column. A has-many repeater suits a few records that only make sense with their owner; a [relation manager](resources.md#relation-managers) suits many, or records with a table and actions of their own.

```rust
# use app::*;
use halogen::form::{Form, Repeater, TextInput, TimePicker, Toggle, field};
use halogen::table::{Table, TextColumn};

use crate::models::{AgendaItem, Meetup, MeetupPolicy, Speaker};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            // Guest speakers have no account; a keynote speaker leaves an email.
            Repeater::new(Meetup::speakers)
                .schema(|speaker: Form<Speaker>| {
                    speaker.columns(2).components((
                        TextInput::new(Speaker::name).required().max_length(100),
                        TextInput::new(Speaker::topic).required().max_length(255),
                        TextInput::new(Speaker::minutes).required().min_value(5).max_value(120),
                        Toggle::new(Speaker::keynote),
                        TextInput::new(Speaker::email)
                            .email()
                            .required_when(field(Speaker::keynote).is_true()),
                    ))
                })
                .item_label(Speaker::name)
                .add_action_label("Add speaker")
                .max_items(8)
                .cloneable()
                .collapsible(),
            // The agenda's slots are records of their own, written in order.
            Repeater::has_many(Meetup::agenda_items)
                .schema(|slot: Form<AgendaItem>| {
                    slot.columns(3).components((
                        TextInput::new(AgendaItem::title).required().max_length(255),
                        TimePicker::new(AgendaItem::starts_at).required().without_seconds(),
                        TextInput::new(AgendaItem::minutes).min_value(5).max_value(240),
                    ))
                })
                .label("Agenda")
                .item_label(AgendaItem::title)
                .order_column(AgendaItem::position)
                .max_items(12),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}
# fn main() {}
```

A list of more than 500 items fails with a `413` before any item is validated, whether a save submits it or the edit page loads it. `max_items_for_processing` changes the limit and `without_max_items_for_processing()` lifts it; neither is `max_items`, which validates the list.

A `Builder` composes a list from blocks of several types, bound to a `Json<Vec<E>>` column of an enum that derives `halogen::Blocks`, with `#[serde(tag = "type", content = "data")]`, each of whose variants holds a struct that derives `halogen::Input`. `block` declares a type and its form, which takes only the fields of that variant's struct, and the server validates each block as a repeater's item, reporting its errors under a path such as `sections.0.data.title`. A newsletter issue is composed from headings, stories and sponsors:

```rust
# use app::*;
use halogen::form::{Builder, Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{HeadingBlock, Issue, IssuePolicy, IssueSection, SponsorBlock, StoryBlock};

#[halogen::resource(model = Issue, policy = IssuePolicy, record_title_attribute = Issue::subject)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::number).required().min_value(1).unique(),
            TextInput::new(Issue::subject).required().max_length(150),
            Builder::new(Issue::sections)
                .block(IssueSection::heading, |heading| {
                    heading.components((TextInput::new(HeadingBlock::content).hidden_label().required(),))
                })
                .block(IssueSection::story, |story| {
                    story.components((
                        TextInput::new(StoryBlock::title).required().max_length(150),
                        Textarea::new(StoryBlock::summary).required().rows(3).max_length(500),
                        TextInput::new(StoryBlock::url).label("URL").required().url(),
                    ))
                })
                .block(IssueSection::sponsor, |sponsor| {
                    sponsor.columns(2).components((
                        TextInput::new(SponsorBlock::name).required().max_length(100),
                        TextInput::new(SponsorBlock::url).label("URL").required().url(),
                    ))
                })
                .add_action_label("Add a section")
                .max_items(20)
                .collapsed(),
        ))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject).searchable(),))
    }
}
# fn main() {}
```

`TagsInput` edits a list of short texts, with `suggestions` that the user may still go beyond, or with `TagsInput::separated(Meetup::keywords, ",")` a `String` of them. `KeyValue` edits a map of text, such as a venue's Wi-Fi network and door code, with `key_label`, `value_label` and their placeholders.

## Validation

Validation runs on the server with Laravel for Rust's validator, on the rules that the fields declare:

- `required()`, `required_on(Operation::Create)`, and the [conditional](#conditions) `required_when` and `required_if(Post::stage, Stage::Ready)`, which is `required_when(field(Post::stage).eq(..))` with the value typed by its column.
- `unique()`, on the model's table and connection, ignoring the record being edited, and `unique_where(|rule| ..)`, which narrows the rows it compares with on laravel-rust's `Unique` builder.
- On text: `min_length`, `max_length`, `length`, `regex`, `alpha`, `alpha_num`, `alpha_dash`, `uuid`, `ip`, `json`, `hex_color`, `one_of` and `not_one_of`.
- Rules that read other fields, each taking a typed column: `confirmed()`, which compares `password` with a `password_confirmation` field, `same(User::email)`, `prohibited()`, `prohibited_if`, `prohibited_unless` and `prohibits`, besides the number and date comparisons above.
- Any other `laravel::validation::Rule` with `rule(Rule::starts_with(["https://"]))`.

`validation_attribute("stream address")` names the field in its messages, and `validation_message(RuleKind::Unique, "..")` replaces the message of one kind of its rules. The browser checks `required`, the length limits, `regex`, `alpha`, `alpha_num`, `alpha_dash`, `uuid`, `hex_color`, a number's bounds and step, and the input types too; a `regex` compiles with JavaScript's `v` flag there, so anchor it and escape a `-` at the end of a class. A rule added with `rule(..)` runs on the server only. A resource's [`rules`](resources.md#rules-that-need-the-user) adds rules that need the acting user or the record. The Forge's top-level categories each need their own name, and its staff type their password twice:

```rust
# use app::*;
use halogen::form::{Form, Operation, RuleKind, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy, User, UserPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, record_title_attribute = Category::name)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name)
                .required()
                .max_length(255)
                .unique_where(|rule| rule.filter(Category::parent_id.is_null()))
                .validation_message(RuleKind::Unique, "A top-level category already has this :attribute."),
            TextInput::new(Category::slug)
                .required()
                .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
                .not_one_of(["feed", "search", "admin"])
                .unique(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name).sortable().searchable(),))
    }
}

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
            TextInput::new(User::password)
                .password()
                .revealable()
                .required_on(Operation::Create)
                .min_length(8)
                .confirmed(),
            TextInput::virtual_field("password_confirmation").label("Confirm password").password(),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

## Who sees and changes a field

| Option | The field |
|---|---|
| `hidden_on(Operation::Edit)`, `visible_on(Operation::View)` | Is left out of that page, or of every other: the create, edit or View page. |
| `disabled()`, `disabled_on(Operation::Edit)` | Shows disabled, everywhere or on that page. |
| `read_only()` | Shows its value without letting the user change it. |
| `visible_to(PostPolicy::feature)` | Shows only to the users that the policy method allows. |
| `editable_by(PostPolicy::publish_posts)` | Shows to everyone, and only the users that the policy method allows may change it; the others see it read-only. |

A field that a page hides, disables or shows read-only submits nothing: the server neither validates nor writes it, whatever the request sends, so an edit keeps the record's value and a create leaves the column to its database default or a hook. `visible_to` and `editable_by` take a `#[policy]` method without a record, which the server calls when it builds the page and again when it validates; for a user whom `visible_to` denies, the pages leave the field and its value out. A `Hidden` field's value comes from the browser like any other input, so a user can change it: check what users may not choose, such as a post's author, with the resource's `rules`.

## Conditions

`visible_when`, `hidden_when`, `required_when` and `disabled_when` take a condition on the form's values, built with `halogen::form::field` and combined with `and`, `or` and `not`, or `!`. What a condition can ask of a field depends on its column's type, so one that doesn't fit the column doesn't compile, and the error's note names the columns it takes:

| Condition | Column | Holds when the value |
|---|---|---|
| `field(Issue::status).eq("scheduled")`, `field(Post::stage).is_in(["in_review", "ready"])` | Any | Equals the value, or one of the values. A list holds `is_in` when one of its items does. |
| `field(Post::cover).filled()`, `field(Post::cover).blank()` | Any | Is filled, or isn't: `null`, blank text, an empty list and an empty object are blank, while `false` and `0` are filled. |
| `field(Post::published).is_true()` | `bool` | Is on. |
| `field(Meetup::capacity).gt(100)`, `gte`, `lt`, `lte` | A number, a `Timestamp`, a `civil::Date` or a `civil::DateTime`, or an `Option` of one | Is greater than, at least, less than or at most a value or another field's value: `field(Meetup::reserved_seats).gte(field(Meetup::capacity))`. |
| `field(Post::title).contains("Rust")`, `field(Meetup::stream_url).starts_with("https://")` | `String`, `Option<String>` | Holds the text, or starts with it, case-sensitively. |
| `field(Meetup::languages).count_gt(1)` | A list | Holds more than that many items. |

A comparison is bounded by the column's type: a number compares with a number of any type, or a number field, and a date with a value or a field of its own type, such as `field(Post::published_at).lt(Timestamp::now())`, so comparing a number with a date, or an instant with a calendar date, doesn't compile. A field without a value compares with nothing: every comparison fails for it, and its `not` holds. A select's value compares as the text it submits, so `eq("ready")` matches the `Stage::Ready` option, and a select of numbers compares as its numbers.

The browser evaluates the conditions as the user edits the form, without a request and without evaluating code, and the server evaluates them again when it validates: a field that a condition hides or disables is neither validated nor written, and reads as `null` in the other conditions. Conditions that read each other in a cycle, including through a field that a comparison reads, fail the boot. A layout's conditions show and hide every field it holds, as the `Group` below does, and a `Callout` with a condition shows a notice only while it holds, as the meetup's warns once the sponsors' seats take the whole capacity.

```rust
# use app::*;
use halogen::Status;
use halogen::form::{Callout, Form, Group, Select, TextInput, Toggle, field};
use halogen::table::{Table, TextColumn};
use laravel::validation::Rule;

use crate::models::{Meetup, MeetupPolicy, Venue};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.columns(2).components((
            TextInput::new(Meetup::title).required().max_length(255).column_span_full(),
            Toggle::new(Meetup::online).inline(false).default(false),
            // An online meetup has no venue.
            Select::relationship(Meetup::venue_id, Venue::name)
                .label("Venue")
                .preload()
                .hidden_when(field(Meetup::online).is_true())
                .prohibited_if(Meetup::online, true),
            Group::new()
                .visible_when(field(Meetup::online).is_true())
                .column_span_full()
                .schema((
                    Callout::new("Online meetups are recorded")
                        .description("Attendees agree to the recording when they join the stream.")
                        .status(Status::Info),
                    TextInput::new(Meetup::stream_url)
                        .label("Stream URL")
                        .url()
                        .rule(Rule::starts_with(["https://"]))
                        .validation_attribute("stream address")
                        .required(),
                )),
            // The RTMP key is written, never sent back to the browser.
            TextInput::new(Meetup::stream_key)
                .password()
                .revealable()
                .visible_when(field(Meetup::online).is_true().and(field(Meetup::stream_url).filled())),
            TextInput::new(Meetup::capacity).min_value(1).placeholder("Unlimited"),
            // Sponsors' seats come out of the capacity, which an unlimited meetup lacks.
            TextInput::new(Meetup::reserved_seats)
                .min_value(0)
                .lte(Meetup::capacity)
                .visible_when(field(Meetup::capacity).filled()),
            Callout::new("Sponsors hold every seat")
                .description("Public registration has no seats left until the capacity grows.")
                .status(Status::Warning)
                .visible_when(field(Meetup::reserved_seats).gte(field(Meetup::capacity)))
                .column_span_full(),
            Select::new(Meetup::paid).boolean().label("Paid entry").default(false),
            // A price only for paid entry.
            TextInput::new(Meetup::price)
                .min_value(10_000)
                .multiple_of(1_000)
                .suffix("₫")
                .required_when(field(Meetup::paid).is_true())
                .disabled_when(field(Meetup::paid).is_true().not())
                .prohibited_unless(Meetup::paid, true),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}
# fn main() {}
```

## Derived and transformed values

- `derive_from(Category::name, Derive::Slug)` fills a `TextInput` or `Textarea` from another text field as the user types, until the user edits it: `Derive::Slug` as a URL slug, `Derive::Copy` as it is, `Derive::Lowercase` in lowercase. The browser derives the value, and the server validates it as any other.
- `dehydrate_state(|value| ..)` turns the field's JSON value before it is validated and written, as The Forge lowercases a subscriber's email, and `format_state(|value| ..)` turns the record's value before the edit and View pages show it, such as cents into a price. Each call adds a step after the earlier ones.
- `Hidden` writes a value that the user doesn't see: its `default` on the create page, and the record's own value on the edit page. A user can still change it, as [Who sees and changes a field](#who-sees-and-changes-a-field) says.

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Derive, Form, Hidden, TextInput};
use halogen::json::Value;
use halogen::table::{Table, TextColumn};

use crate::models::{Subscriber, SubscriberPolicy, Tag, TagPolicy};

#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::name)]
impl TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required().max_length(255).unique(),
            TextInput::new(Tag::handle)
                .derive_from(Tag::name, Derive::Lowercase)
                .prefix("#")
                .required()
                .alpha_num()
                .unique(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((TextColumn::new(Tag::name).sortable().searchable(),))
    }
}

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((
            // Addresses are stored lowercased, so that a reader can't subscribe twice in two cases.
            TextInput::new(Subscriber::email)
                .email()
                .required()
                .unique()
                .suffix_icon(Icon::Mail)
                .dehydrate_state(|email| match email {
                    Value::String(email) => Value::String(email.trim().to_lowercase()),
                    other => other,
                }),
            TextInput::new(Subscriber::first_name).required().max_length(100),
            // Imports write `import`, the website `website`.
            Hidden::new(Subscriber::source).default("panel"),
        ))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email).sortable().searchable(),))
    }
}
# fn main() {}
```

## Live fields

A field with `after_state_updated` is live: when the user changes it, the browser sends the form's state to the server, which runs the hook and answers with what it changed, so that a form fills or adjusts its fields from the database as the user goes. The hook is an `async fn`, or an async closure such as `async |state: &mut FormState<Meetup>, user: &User| { .. }`, that takes the form's `FormState` and the panel's user and returns `laravel::Result<()>`. The Forge fills a meetup's capacity with the room's when the organiser chooses its venue:

```rust
# use app::*;
use halogen::form::{Form, FormState, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Meetup, MeetupPolicy, User, Venue};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            Select::relationship(Meetup::venue_id, Venue::name)
                .label("Venue")
                .preload()
                .after_state_updated(fill_capacity),
            TextInput::new(Meetup::capacity).min_value(1).placeholder("Unlimited"),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}

/// A meetup fills the room it's held in, which the organiser can still lower for a smaller event.
async fn fill_capacity(state: &mut FormState<Meetup>, _user: &User) -> laravel::Result<()> {
    if let Some(venue) = state.get(Meetup::venue_id).flatten()
        && let Some(venue) = Venue::find(venue).await?
    {
        state.set(Meetup::capacity, venue.capacity);
    }
    Ok(())
}
# fn main() {}
```

`FormState` reads and changes the form as the browser holds it, by typed column:

| Method | |
|---|---|
| `get(Meetup::venue_id)` | The field's value, of the type its field writes, or `None` when the state holds no value that the column takes, such as a field the user may not see. An `Option` column's empty value is `Some(None)`. |
| `set(Meetup::capacity, 120)` | Sets the field's value, which the page shows as if the user had entered it. |
| `set_options(Meetup::level, [(Level::Open, "Open to all")])?` | Replaces the options that a select offers, those that it loads from the server too. The save still checks the choice against the select's own options, so these narrow them. |
| `set_hidden`, `set_required`, `set_disabled` | Shows the field hidden, required or disabled on the page, or not. A field shown hidden or disabled submits nothing. |
| `operation()` | The page the form is on: `Operation::Create` or `Operation::Edit`. |

A live field sends the state as its value changes. `live_on_blur()` sends it once the user leaves the field after changing it, and `live_debounced(Duration::from_millis(500))` once its value has stopped changing for that long, which suits a text input; `live()` restores the default. A field without `after_state_updated` sends nothing, whatever these say.

The browser posts the state to `{panel}/{resource}/form-state`, which is authorized as the page's save is and writes nothing: the create page's by the policy's `create`, and the edit page's by its `update` of the record, within the resource's query scope, so a user who may not save the form gets a `403` and a record outside the scope a `404`. The hook reads only the fields that the page shows the user, its values reach only the fields that the user may change, and a field that the user may not change can't be live for them. The requests share the throttle of live validation, 60 a minute per user.

A field that the user edits while a change is on its way keeps what they typed, and the page drops an answer that a later change or a save overtook. A save sends a change that waits for its debounce first, and goes once the changes before it are answered, so that the form saves what the hook set; a change waits for a save in turn.

What a hook changes is what the page shows. The save validates by the fields' own rules and conditions, which the server evaluates again, so a field that a save must leave out or require takes `visible_when`, `disabled_when` or `required_when`, and the hook sets the values those conditions read; a [condition](#conditions) also shows or hides a field without a request, where a hook needs one. Only a resource's create and edit forms send their state: a live field in an action's modal, a schema page, the dashboard's filters, a relation manager's form or a repeater's or builder's item fails the boot.

## Layouts

A layout arranges the components it holds and writes nothing itself: its fields are validated and written as the form's, and a layout that a page or a condition hides hides its fields too. `form.components((..))`, and a layout's `schema((..))`, take a tuple of up to 32 components, or an array or `Vec` of one type; call it again to add more, as The Forge's long post form does. A field bound to another model's column doesn't compile, and the error points at that field rather than at the whole list.

| Layout | Arranges |
|---|---|
| `Form::columns(2)` | The form's own grid. A component spans one column unless `column_span` or `column_span_full` says otherwise. |
| `Section::new("Publishing")` | Under a heading, with `description`, `collapsible` and `collapsed`, and on a View page `lazy`, which loads its entries once the section shows. |
| `Grid::new()` | In a grid of two columns from `sm` up, or of `columns(3)`, or of `Breakpoints` that change it with the screen's width. |
| `Fieldset::new("Address")` | In a bordered group with a legend, in two columns from `sm` up unless `columns` says otherwise, or `without_border()`. |
| `Group::new()` | In one column, or `columns(2)`, without a frame, often to show or hide several components with one condition. |
| `Callout::new("..")` | A notice among the fields, with `description`, a `status` that gives its color and icon, or `color` and `icon`. |
| `Tabs::new().tab(Tab::new("Profile").icon(..).schema(..))` | One tab at a time, kept in the `?tab=` query string, with the list of tabs beside them with `vertical()`. A tab whose fields fail to save shows how many errors it holds, which screen readers read apart from its label, as "Profile, 1 error". |
| `Wizard::new().step(Step::new("Compose").description(..).schema(..))` | One step at a time, kept in `?step=`, submitting on the last. A save whose errors are on an earlier step goes back to it. |

Every layout takes the grid options `column_span`, `column_span_full` and `column_start`. A `Wizard`'s "Next" sends the step's fields to the form's own `store` or `update` route as a [Precognition](https://laravel.com/docs/precognition) request: the server authorizes it as the save, validates only those fields, and stops before it writes. Precognition requests are throttled to 60 a minute per user. The post form lays out its taxonomy in two columns from `md` up, and its publishing in a section:

```rust
# use app::*;
use halogen::form::{Breakpoints, DateTimePicker, Form, Grid, Section, Select, Tab, Tabs, TextInput, Toggle, field};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Post, PostPolicy, Stage, Tag};

/// One column on phones, two from `md` up.
fn two_from_md() -> Breakpoints<u8> {
    Breakpoints {
        md: Some(2),
        ..Breakpoints::default()
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255).autofocus(),
            Grid::new().columns(two_from_md()).schema((
                Select::new(Post::stage).enum_options().default(Stage::Draft),
                Select::belongs_to_many(Post::tags, Tag::name),
            )),
            Section::new("Publishing")
                .description("When and to whom readers see the post.")
                .collapsible()
                .schema((
                    Toggle::new(Post::published)
                        .on_icon(Icon::Eye)
                        .off_icon(Icon::EyeOff)
                        .on_color(Color::Success)
                        .editable_by(PostPolicy::publish_posts),
                    DateTimePicker::new(Post::published_at)
                        .visible_when(field(Post::published).is_true())
                        .editable_by(PostPolicy::publish_posts),
                )),
            Tabs::new()
                .tab(Tab::new("Search engines").icon(Icon::Search).schema((
                    TextInput::new(Post::seo_title).label("SEO title").max_length(255),
                )))
                .tab(Tab::new("Syndication").icon(Icon::Globe).schema((
                    TextInput::new(Post::canonical_url).label("Canonical URL").url().disabled(),
                ))),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```
