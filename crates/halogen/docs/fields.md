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

A resource's `form` builds its create and edit pages, and its View page shows the same fields read-only unless the resource has an [infolist](entries.md). Each field is bound to a typed column of the model, such as `Post::title`, never to a string, and compiles only on the column types that it can edit: `Toggle::new(Post::title)` is a compile error whose note lists the fields that take a `bool`.

The server decides what a form writes. Each field adds its rules to the server's validation, and hands the browser the ones that it can check itself, which only spares the user a round trip. The field decodes its input as its column's type, so a value of another type is a field error rather than a write, and the resource writes the value through the model's setter, so the model's hooks and events run. A column of a type of your own works with the fields that write any column, such as `Select` and `Hidden`, once the type implements `halogen::form::FormValue`, which decodes its JSON input.

A create gives a value to every column that the model requires: each one that is neither an `Option` nor `#[default]`, nor the key or a timestamp. As the panel boots, it checks that the field of each such column is required on create, has a `default`, or is filled on create.

The same fields build an [action's modal](actions.md#modals-and-input), a [schema page](panel.md#schema-pages) and the [dashboard's filters](panel.md#dashboard-filters). There they are bound to the typed keys of a struct that derives `halogen::Input` rather than to a model's columns.

## Available fields

| Field | Column types | Options of its own |
|---|---|---|
| `TextInput` | `String`, an integer, a float, a `Decimal`, an IP address or a `PasswordHash`, or an `Option` of any of them but `PasswordHash` | `email`, `password`, `revealable`, `tel`, `url`, `numeric`, `integer`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`, `default`; on a number or a `Decimal`, `min_value`, `max_value`, `step`, `multiple_of`, `gt`, `gte`, `lt`, `lte`; the [text rules](#validation) |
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
| `Hidden::fill_on_create(Post::user_id, \|user: &User\| user.id)` | Any column a form writes | None: no page shows or sends it |
| `FileUpload` | A path, a `String`, or a list of them, or an `Option` of one | `disk`, `directory`, `visibility`, `image`, `accepted_file_types`, `max_size_kb`; on a list, `reorderable` |
| `RichEditor` | HTML in a `String`, or TipTap JSON in a `Json<Value>`, or an `Option` of one | `toolbar_buttons`, `disable_toolbar_buttons`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_visibility`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` |
| `MarkdownEditor` | `String`, `Option<String>` | `toolbar_buttons`, `disable_toolbar_buttons`, `default`, the text rules |
| `TagsInput` | A list of text, or with `TagsInput::separated(column, ",")` a `String` | `suggestions`, `max_items_for_processing` |
| `KeyValue` | `Json<BTreeMap<String, String>>`, or an `Option` of one | `key_label`, `value_label`, `key_placeholder`, `value_placeholder` |
| `Repeater` | A `Json<Vec<T>>` of a struct that derives `halogen::Input`, or an `Option` of one | `schema`, `item_label`, `add_action_label`, `min_items`, `max_items`, `cloneable`, `collapsible`, `collapsed`, `without_reordering`, `without_adding`, `without_deleting`, `max_items_for_processing`, `without_max_items_for_processing` |
| `Repeater::has_many(Meetup::agenda_items)` | None: a `#[has_many]` relation | as `Repeater`, and `order_column` |
| `Builder` | A `Json<Vec<E>>` of an enum that derives `halogen::Blocks`, or an `Option` of one | `block`, and the options of `Repeater` but `schema` and `item_label` |

When no field fits, a [custom field](plugins.md#custom-fields-columns-and-entries) renders a control of your own in React. To show a value in a form without writing it, place an [entry](entries.md#entries-in-forms) among the fields.

## Options of every field

Every field takes these options:

- `label` sets the words above the field, or a key of the application's [catalog](panel.md#languages), which shows in the request's locale. Without one, the field reads its column's name in sentence case, so `published_at` reads "Published at".
- `placeholder` shows text in the empty input, `helper_text` shows a hint below the field, and `hint` a short note beside its label, after the icon of `hint_icon`.
- `hidden_label()` hides the label from sight, while screen readers still read it.
- `hint_action::<A>()` shows a [form action](actions.md#form-actions) beside the hint, such as "Send a test email" beside an address, and `hint_client_action` one that the browser runs alone, such as "Generate from name" beside a slug. A `TextInput` also shows them before or after its input, inside its box, with `prefix_action`, `suffix_action`, `prefix_client_action` and `suffix_client_action`.
- `autofocus()` focuses the field when the page opens. The first such field of the page takes the focus.
- `column_span(2)`, `column_span_full()` and `column_start(2)` place the field in the form's grid (see [Layouts](#layouts)).

An option that shows an icon, such as `hint_icon`, `prefix_icon` or `on_icon`, takes a `halogen::Icon`: a lucide icon, such as `Icon::Globe`, or with `Icon::custom("forge-anvil")` one that the application's asset module draws (see [Icons](panel.md#icons)).

Every field also takes the [validation](#validation) rules that aren't about text, numbers or dates, the access options of [Who sees and changes a field](#who-sees-and-changes-a-field), the [conditions](#conditions), the [transforms](#derived-and-transformed-values) and the [live options](#live-fields). `default` belongs to the fields that the table above lists it for: it is the value that the create page starts with, unless the page's URL [fills the field](resources.md#linking-to-a-resources-pages), and that a create writes when its input leaves the field out.

## Text

`TextInput` is a single-line input. `email()`, `tel()` and `url()` make it an input of that kind, whose format the server checks too, and `password()` a masked one. On a text column, `numeric()` and `integer()` require a number that the column keeps as text.

On a number column, the input asks for a number, and on a column of any Rust integer type, from `i8` to `u64` and `usize`, for a whole one. Its bounds take the column's own number type, as `min_value(1)` on an `i32` column or `min_value(0.5)` on an `f64` one. `multiple_of` checks a step on the server, while `step` only sets the browser's arrows, and `gt`, `gte`, `lt` and `lte` compare the number with another number field's. A JavaScript number holds integers exactly only up to 2<sup>53</sup>, so an integer past that, such as a large `u64` key, reaches the browser as text, and every field and filter reads it back in either form.

A `laravel::numeric::Decimal` column, such as a price, asks for text that reads as a number and sends its digits as typed, so that no float rounds them on the way. Its value travels as text, such as `"19.99"`, its bounds and step are written as `f64`, as in `min_value(0.01)`, and a column shows it in a currency with [`money("EUR")`](columns.md#text-columns). An `IpAddr` column requires an IP address of either version, and an `Ipv4Addr` or `Ipv6Addr` column one of its own version, with no option to add.

A password input never shows the record's value, and a `PasswordHash` column always takes one, whose setter hashes the plaintext. A blank password isn't written, so leaving it empty on the edit page keeps the current one, and `revealable()` adds a button that shows what was typed. The compiler holds these options to their columns: `revealable` needs `password()`, and the number options a number or `Decimal` column. The Forge's venues use most of them:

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

`Textarea` takes several lines of text: `rows(3)` sets how many show, and `autosize()` grows it with its text, so that it never scrolls. `TextInput`, `Textarea` and `MarkdownEditor` take the text rules of [Validation](#validation).

## Choices

`Select`, `Radio`, `CheckboxList` and `ToggleButtons` offer a set of options, and the server accepts only their values. An option whose value doesn't fit the column's type panics as the panel builds the form, so a typo keeps the panel from booting.

An enum column offers its variants with `enum_options()` once the enum derives `halogen::HasLabel` and `halogen::HasOptions`. Each variant is labelled by its `#[label("..")]`, or else by its name in sentence case, and written by its serde name. The enum can also give each variant a `halogen::Color` with `#[derive(halogen::HasColor)]` and `#[color(..)]`, a `halogen::Icon` with `HasIcon` and `#[icon(..)]`, and a description with `HasDescription` and `#[description("..")]`:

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

`Stage::options()` lists the variants with their labels, for `ToggleButtons::options`, a column's `labels` or a filter's `options`. An enum that derives `HasColor` or `HasIcon` names a color and an icon for every variant, while `HasDescription` leaves a variant without a `#[description]` undescribed. `Stage::colors()`, `Stage::icons()` and `Visibility::descriptions()` list them in the variants' order, for the `colors` and `icons` of toggle buttons, badges and icons and for a radio's `descriptions`, so that a post's stage looks the same on its form's buttons, in the list and on its View page. A builder takes these lists rather than reading the enum's traits itself, because Rust has no specialization to tell an enum that derives them from one that doesn't.

On a `bool` column, `boolean()` offers "Yes" and "No". `option_groups` puts options under headings, and `disable_option_when` shows some options that neither the user nor a write may choose. On a list column, `multiple()` chooses several options, between `min_items` and `max_items` of them. A write that sends a multiple select, a checkbox list or a tags input more than 500 values is a `422` on the field before any value is read: `max_items_for_processing` moves that cap, and `without_max_items_for_processing()` lifts it. A select's `default_for(|user: &User| ..)` starts the create page with a value that depends on the user who opens it, which they may still change; a value that isn't theirs to choose is [`Hidden::fill_on_create`](#who-sees-and-changes-a-field)'s. A meetup's form chooses its kind, its level and its languages:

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

A `Radio` explains each option below it with `descriptions`, and `inline()` lays its options in a row. `ToggleButtons` shows the options as buttons, with `icons` and `colors`, and `grouped()` joins the buttons into one control. `Toggle` switches a `bool` on and off, with `on_icon`, `off_icon`, `on_color` and `off_color`. `Checkbox` checks a `bool`, and `accepted()` requires it checked, as terms are, while `declined()` requires it unchecked.

A select's options can depend on the form. `options_from(Post::category_id, subcategories)` loads them from an async function of another field's value, as a post's subcategory follows its category, and `options_from((Booking::venue_id, Booking::floor), rooms)` from a function of a tuple of up to four fields' values, such as `|(venue, floor): (i64, i32)| async move { .. }`. The function runs on the server, so it may query the database, and it isn't called while a parent has no value, which leaves the select without options. A moment after a parent's value changes, the page loads the options again and drops a choice that they don't include. A write may choose only among the options of the parents' values that it writes.

## Relationships

`Select::relationship(Post::user_id, User::name)` chooses a related record for a foreign key, labelled by a text column of the related model. The column holds the related model's key, or an `Option` of it, so a column of another type, such as `Post::title`, doesn't compile. In a resource's form, the panel fails to boot unless one of the model's `#[belongs_to]` relations holds its key in that column; an action's input has no relations, and chooses a record for any column of the key's type.

The options come from the panel's resource of the related model, and the panel fails to boot without one. The select offers only the records of that resource's `query` scope, and only to a user whom its `view_any` allows, and a write that chooses any other record is a field error. `Select::belongs_to_many(Post::tags, Tag::name)` and `CheckboxList::belongs_to_many(User::categories, Category::name)` choose several records of a `#[belongs_to_many]` relation, which the save syncs in its transaction; the checkbox list shows the first 50 records by title. Their writes have the 500-value cap of the other list inputs, drop repeated keys, and check the added keys with one query.

```rust
# use app::*;
use halogen::form::{Form, Hidden, Operation, Select, TextInput, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Post, PostPolicy, Tag, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            // A new post's author is whoever creates it, and the edit page shows whose post it is.
            Hidden::fill_on_create(Post::user_id, |user: &User| user.id),
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .hidden_on(Operation::Create)
                .read_only(),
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

A relationship select loads its first options when it opens, or with `preload()` as soon as it shows, which suits a magazine's few categories. As the user types, it searches the related records on the server by its title column, or by the columns of `searchable_columns`. `modify_query` narrows both the options and what a write may choose. `option_label` labels each option from its whole record, and `ignore_record()` leaves out the record being edited, as a category can't be its own parent. A read-only select shows the related record's title, as the post's author shows on its edit page.

## Dates and times

`DateTimePicker` reads and shows an instant in the [panel's time zone](panel.md#time-zones), names that zone beside its input, and stores the instant in UTC. `timezone("Asia/Ho_Chi_Minh")` gives one picker a zone of its own, an IANA name, and a name that the zone database doesn't know panics as the panel builds the form.

On a `civil::DateTime` column the picker picks a wall time: a date and a time of day that no time zone shifts. On a `civil::Date` column, or as `DatePicker`, which is `DateTimePicker` with `without_time()`, it picks a day. A day picked for a `Timestamp` column is stored as its midnight UTC, so it reads the same in every zone, and one for a `civil::DateTime` column as its midnight. A day and a wall time have no zone, so `timezone` on a `civil::Date` or `civil::DateTime` column panics as the panel builds the form.

`min_date` and `max_date` bound the days that the picker offers and the server accepts. An instant's day is its day in the picker's zone, a wall time's day is its own, and a picker without the time compares the day that it picked. `after`, `after_or_equal`, `before` and `before_or_equal` compare the value with another date field's on the server. `TimePicker` picks a time of day for a `civil::Time` column, and `without_seconds()` leaves the seconds out of either picker.

The Forge's meetups run on Hanoi time, so an organiser who works from another zone still schedules them in Hanoi's:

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

A `FileUpload` uploads each file as soon as the user picks it, to `{panel}/uploads`. That request validates the file by the field's rules, `image`, `accepted_file_types` and `max_size_kb`, keeps it on the panel's [files disk](panel.md#requests-and-writes) for a day, and answers a token, bound to the session, that the form submits in the file's place. The save copies each upload to the field's disk and directory within its transaction, and once the transaction commits, deletes the upload and any file that the save took off the record. A save accepts only those tokens, `null`, and the paths that the record already holds, so another record's path or a forged token is a `422`.

The edit and View pages preview the files, those of a private disk through signed URLs that last 30 minutes. The disk named `public` is public and every other disk private, unless `visibility(FileVisibility::Public)` or `FileVisibility::Private` says otherwise. On a list column, a `FileUpload` takes several files, and `reorderable()` lets the user order them.

A `RichEditor` is a TipTap editor that writes HTML to a text column, or TipTap's JSON document to a `Json<Value>` column. The server sanitizes every save against the elements, attributes and URL schemes that the editor writes, whatever the browser sends, so a `<script>`, an `onerror` attribute or a `javascript:` link never reaches the database. Its images upload as a `FileUpload`'s files do: images of up to 12 MB on the default disk, unless the `file_attachments_*` options say otherwise. The content holds each image's path in `data-id`. A save rejects an ID that is neither an upload of the field nor an image that the record already holds, and deletes the images that it took out of the content.

A `MarkdownEditor` stores the Markdown as written, raw HTML included. Its preview renders it with marked and sanitizes the HTML with DOMPurify, and wherever your application renders it, sanitize it too.

`toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])` sets an editor's toolbar as groups of buttons, and `disable_toolbar_buttons` takes some buttons off the default toolbar. A `MarkdownEditor` takes `MarkdownEditorTool`s.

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

A `Repeater` edits a list of items, each of which fills a small form of its own. It is bound to a `Json<Vec<T>>` column of a struct that derives `halogen::Input`, and the item form's fields take the struct's typed keys, such as `Speaker::name`. The server validates each item by its form's rules, reading the item's own values in its conditions, and reports an item's errors under its path, such as `speakers.0.name`. An item form holds only fields that need nothing beyond the item, so a `unique`, file, relationship or `options_from` field, a `visible_to`, `editable_by` or live one, or a has-many repeater in it fails the boot.

`Repeater::has_many(Meetup::agenda_items)` edits the records of a `#[has_many]` relation instead. The save writes them after the record, in its transaction and through the related model's setters: an item with a record's key updates that record, any other item creates one, and the records that the save leaves out are deleted, unless the repeater is `without_deleting()`. The policy of the related model's resource authorizes each write, and a denial rolls back the whole save. `order_column` keeps the items' order in an integer column. A has-many repeater suits a few records that only make sense with their owner; for many records, or records with a table and actions of their own, use a [relation manager](resources.md#relation-managers).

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

A repeater or builder processes at most 500 items: a longer list fails with a `413` before any item is validated, whether a save submits it or the edit page loads it. `max_items_for_processing` moves that limit and `without_max_items_for_processing()` lifts it. Neither is `max_items`, which is a validation rule on the list.

A `Builder` composes a list from blocks of several types. It is bound to a `Json<Vec<E>>` column of an enum that derives `halogen::Blocks`, with `#[serde(tag = "type", content = "data")]`, each of whose variants holds a struct that derives `halogen::Input`. `block` declares a type with its form, which takes only the fields of that variant's struct. The server validates each block as it does a repeater's item, and reports its errors under a path such as `sections.0.data.title`. A newsletter issue is composed of headings, stories and sponsors:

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

`TagsInput` edits a list of short texts, offering `suggestions` that the user may still go beyond, or with `TagsInput::separated(Meetup::keywords, ",")` the same texts joined in a `String`. `KeyValue` edits a map of text to text, such as a venue's Wi-Fi network and door code, with `key_label`, `value_label` and their placeholders.

## Validation

The fields' rules run on the server, through Laravel for Rust's validator:

- `required()` and `required_on(Operation::Create)`, and the [conditional](#conditions) `required_when` and `required_if(Post::stage, Stage::Ready)`, which is `required_when(field(Post::stage).eq(..))` with its value typed by the column.
- `unique()`, checked on the model's table and connection and ignoring the record being edited, and `unique_where(|rule| ..)`, which narrows the rows that it compares with through laravel-rust's `Unique` builder.
- On text, `min_length`, `max_length`, `length`, `regex`, `alpha`, `alpha_num`, `alpha_dash`, `uuid`, `ip`, `json`, `hex_color`, `one_of` and `not_one_of`.
- Rules that read other fields, each by a typed column: `confirmed()`, which compares `password` with a `password_confirmation` field, `same(User::email)`, `prohibited()`, `prohibited_if`, `prohibited_unless` and `prohibits`, besides the comparisons of [numbers](#text) and [dates](#dates-and-times).
- Any other `laravel::validation::Rule`, through `rule(Rule::starts_with(["https://"]))`.

`validation_attribute("stream address")` names the field in its messages, and `validation_message(RuleKind::Unique, "..")` rewords the message of one kind of its rules. The browser checks `required`, the length limits, `regex`, `alpha`, `alpha_num`, `alpha_dash`, `uuid`, `hex_color`, a number's bounds and step, and the input types as well. There a `regex` compiles with JavaScript's `v` flag, so anchor it and escape a `-` at the end of a character class. A rule added with `rule(..)` runs on the server only, and a resource's [`rules`](resources.md#rules-that-need-the-user) adds the rules that need the acting user or the record.

Each of The Forge's top-level categories needs a name of its own, and its staff type their password twice:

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
| `hidden_on(Operation::Edit)`, `visible_on(Operation::View)` | Is left out of that page, or of every page but that one: the create, edit or View page. |
| `disabled()`, `disabled_on(Operation::Edit)` | Shows disabled, on every page or on that one. |
| `read_only()` | Shows its value without letting the user change it. |
| `visible_to(PostPolicy::feature)` | Shows only to the users that the policy method allows. |
| `editable_by(PostPolicy::publish_posts)` | Shows to everyone, and lets only the users that the policy method allows change it; the others see it read-only. |

A field that a page hides, disables or shows read-only submits nothing. The server neither validates nor writes it, whatever the request sends, so an edit keeps the record's value, and a create leaves the column to its database default or to a hook. `visible_to` and `editable_by` take a `#[policy]` method without a record, which the server calls when it builds the page and again when it validates. For a user whom `visible_to` denies, the pages leave out both the field and its value. A create page's URL [fills](resources.md#linking-to-a-resources-pages) only the fields that the user sees and may change.

A `Hidden` field's value comes from the browser like any other input, so a user can change it. A value that the user may not choose, such as a post's author, is `Hidden::fill_on_create`'s: `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes what the closure gives for the user who creates the record, whatever the input holds. No page shows or sends it, and an update leaves the column as it is, so a field of its own, such as a read-only author select hidden on the create page, shows the value on the edit and View pages. It counts as a `default` for a column that the model requires. The closure takes the panel's user type, and a closure of another type is a server error when a create runs. A check that needs the user and the submitted values together belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

## Conditions

`visible_when`, `hidden_when`, `required_when` and `disabled_when` take a condition on the form's values. A condition starts from `halogen::form::field` and combines with `and`, `or` and `not`, or `!`. What it can ask of a field depends on the field's column type, so a condition that doesn't fit the column doesn't compile, and the error's note names the columns that it takes:

| Condition | Column | Holds when the value |
|---|---|---|
| `field(Issue::status).eq("scheduled")`, `field(Post::stage).is_in(["in_review", "ready"])` | Any | Equals the value, or one of the values. A list holds `is_in` when one of its items does. |
| `field(Post::cover).filled()`, `field(Post::cover).blank()` | Any | Is filled, or isn't: `null`, blank text, an empty list and an empty object are blank, while `false` and `0` are filled. |
| `field(Post::published).is_true()` | `bool` | Is on. |
| `field(Meetup::capacity).gt(100)`, `gte`, `lt`, `lte` | A number, a `Timestamp`, a `civil::Date` or a `civil::DateTime`, or an `Option` of one | Is greater than, at least, less than or at most a value or another field's value: `field(Meetup::reserved_seats).gte(field(Meetup::capacity))`. |
| `field(Post::title).contains("Rust")`, `field(Meetup::stream_url).starts_with("https://")` | `String`, `Option<String>` | Holds the text, or starts with it, case-sensitively. |
| `field(Meetup::languages).count_gt(1)` | A list | Holds more than that many items. |

The column's type also bounds what a comparison compares with. A number compares with a number of any type or with a number field, and a date with a value or a field of its own type, such as `field(Post::published_at).lt(Timestamp::now())`, so comparing a number with a date, or an instant with a calendar date, doesn't compile. A field without a value compares with nothing: every comparison fails for it, and the comparison's `not` holds. A select's value compares as the text that it submits, so `eq("ready")` matches the `Stage::Ready` option, while a select of numbers compares as numbers.

The browser evaluates the conditions as the user edits the form, without a request and without running code, and the server evaluates them again when it validates. A field that a condition hides or disables is neither validated nor written, and reads as `null` in the other conditions. Conditions that read each other in a cycle, including through a field that a comparison reads, fail the boot.

A condition on a layout shows and hides every field it holds, as the `Group` below does for an online meetup's stream. A `Callout` with a condition shows its notice only while the condition holds, as the meetup's warns once the sponsors' seats take the whole capacity:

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

A field can take its value from another field, or turn its value on the way in and out:

- `derive_from(Category::name, Derive::Slug)` fills a `TextInput` or `Textarea` from another text field as the user types, until the user edits it: `Derive::Slug` as a URL slug, `Derive::Copy` as it is, and `Derive::Lowercase` in lowercase. The browser derives the value, and the server validates it as any other.
- `dehydrate_state(|value| ..)` turns the field's JSON value before it is validated and written, as The Forge lowercases a subscriber's email. `format_state(|value| ..)` turns the record's value before the edit and View pages show it, such as cents into a price. Each call adds a step after the earlier ones.
- `Hidden` writes a value that the user doesn't see: its `default` on the create page, and the record's own value on the edit page. A user can still change it, so a value that isn't theirs to choose takes `Hidden::fill_on_create`, as [Who sees and changes a field](#who-sees-and-changes-a-field) explains.
- A resource's [`mutate_before_create`, `mutate_before_save` and `mutate_before_fill`](resources.md#changing-the-forms-data) change several fields' values at once, from the whole form and the record.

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

A live field asks the server to adjust the form while the user fills it. `after_state_updated` makes a field live: when the user changes it, the browser sends the form's state to the server, which runs the hook and answers with what the hook changed, so a form can fill or adjust its fields from the database as the user goes. The hook is an `async fn`, or an async closure such as `async |state: &mut FormState<Meetup>, user: &User| { .. }`, that takes the form's `FormState` and the panel's user and returns `laravel::Result<()>`.

The Forge fills a meetup's capacity with the room's when the organiser chooses its venue:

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
| `get(Meetup::venue_id)` | The field's value, of the type that its field writes, or `None` when the state holds no value that the column takes, such as a field that the user may not see. An `Option` column's empty value is `Some(None)`. |
| `set(Meetup::capacity, 120)` | Sets the field's value, which the page shows as if the user had entered it. |
| `set_options(Meetup::level, [(Level::Open, "Open to all")])?` | Replaces the options that a select offers, including those that it loads from the server. The save still checks the choice against the select's own options, so these can only narrow them. |
| `set_hidden`, `set_required`, `set_disabled` | Shows the field hidden, required or disabled on the page, or not. A field shown hidden or disabled submits nothing. |
| `operation()` | The page that the form is on: `Operation::Create` or `Operation::Edit`. |

By default, a live field sends the state each time its value changes. `live_on_blur()` sends it once the user leaves the field after changing it, and `live_debounced(Duration::from_millis(500))` once the value has stopped changing for that long, which suits a text input; `live()` restores the default. These options do nothing on a field without `after_state_updated`.

The browser posts the state to `{panel}/{resource}/form-state`, which writes nothing and is authorized as the page's save is: the create page's by the policy's `create`, and the edit page's by its `update` of the record, within the resource's query scope. A user who may not save the form gets a `403`, and a record outside the scope a `404`. The hook reads only the fields that the page shows the user, and its values reach only the fields that the user may change, so a field that the user may not change isn't live for them. The requests share the throttle of live validation, 60 a minute per user.

The page keeps the user's edits and the saves in order. A field that the user edits while a change is on its way keeps what they typed, and the page drops an answer that a later change or a save overtook. A save first sends a change that is waiting out its debounce, and goes once the changes before it are answered, so that the form saves what the hook set; a change waits for a save in the same way.

What a hook changes is what the page shows, and the save still validates by the fields' own rules and conditions, which the server evaluates again. A field that a save must leave out or require therefore takes `visible_when`, `disabled_when` or `required_when`, and the hook sets the values that those conditions read. A [condition](#conditions) shows or hides a field without a request, which a hook can't. Only a resource's create and edit forms send their state, so a live field in an action's modal, a schema page, the dashboard's filters, a relation manager's form or a repeater's or builder's item fails the boot. A test changes a live field as the browser does, and asserts on what its hook set (see [Live fields](testing.md#live-fields) in the testing guide).

## Layouts

A layout arranges the components it holds and writes nothing itself: its fields are validated and written as the form's own, and a layout that a page or a condition hides hides its fields too. `form.components((..))` and a layout's `schema((..))` take a tuple of up to 32 components, or an array or `Vec` of one type, and a long form calls `components` again to add more. A field bound to another model's column doesn't compile, and the error points at that field rather than at the whole list.

| Layout | Arranges |
|---|---|
| `Form::columns(2)` | The form's own grid. A component spans one column unless `column_span` or `column_span_full` says otherwise. |
| `Section::new("Publishing")` | Under a heading, with `description`, `collapsible` and `collapsed`, on a View page `lazy`, which loads the section's entries once it shows, and on the edit page `footer_actions([SaveSectionAction])`, which saves the section alone. |
| `Grid::new()` | In a grid of two columns from `sm` up, or of `columns(3)`, or of `Breakpoints` that change the count with the screen's width. |
| `Fieldset::new("Address")` | In a bordered group with a legend, in two columns from `sm` up unless `columns` says otherwise, or without the border with `without_border()`. |
| `Group::new()` | In one column, or `columns(2)`, without a frame, often to show or hide several components with one condition. |
| `Callout::new("..")` | A notice among the fields, with `description`, and a `status` that gives its color and icon, or a `color` and an `icon` of its own. |
| `Actions::new().add::<LocateOnMap>()` | A row of [form actions](actions.md#form-actions) among the fields, for an action that no one field owns, such as "Locate on map" under a venue's address, with `add_client` for one that the browser runs alone. |
| `Tabs::new().tab(Tab::new("Profile").icon(..).schema(..))` | One tab at a time, kept in the `?tab=` query string, with the list of tabs beside them with `vertical()`. A tab whose fields fail to save shows how many errors it holds, which screen readers read with its label, as "Profile, 1 error". |
| `Wizard::new().step(Step::new("Compose").description(..).schema(..))` | One step at a time, kept in `?step=`, submitting on the last. A save whose errors are on an earlier step goes back to that step. |

Every layout takes the grid options `column_span`, `column_span_full` and `column_start`. A `Wizard`'s "Next" sends the step's fields to the form's own `store` or `update` route as a [Precognition](https://laravel.com/docs/precognition) request: the server authorizes it as it would the save, validates only those fields, and stops before it writes. Precognition requests are throttled to 60 a minute per user.

The post form lays out its taxonomy in two columns from `md` up, its publishing in a collapsible section, and its search and syndication settings in tabs:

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

A section whose `footer_actions` hold `SaveSectionAction` shows a Save button under its fields on the edit page. The button sends only the section's fields, with the version that the page opened at, through the update that the page's own save makes: the same policy, validation, hooks, [version check](resources.md#stale-saves) and toast. The other fields keep the user's changes in the form, unsaved, and the page stays on the record. A staff member's new password saves on its own while their profile's changes wait:

```rust
# use app::*;
use halogen::action::SaveSectionAction;
use halogen::form::{Form, Operation, Section, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            Section::new("Password")
                .description("Leave it blank to keep the current one.")
                .footer_actions([SaveSectionAction])
                .schema((
                    TextInput::new(User::password)
                        .password()
                        .revealable()
                        .required_on(Operation::Create)
                        .min_length(8)
                        .confirmed(),
                    TextInput::virtual_field("password_confirmation")
                        .label("Confirm password")
                        .password(),
                )),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```
