# Fields

- [Introduction](#introduction)
- [Available fields](#available-fields)
- [Options of every field](#options-of-every-field)
- [Defaults](#defaults)
- [Text](#text)
- [Choices](#choices)
- [Relationships](#relationships)
- [Dates and times](#dates-and-times)
- [Files and rich content](#files-and-rich-content)
- [Lists and blocks](#lists-and-blocks)
- [Layouts](#layouts)
- [Validation](#validation)
- [Who sees and changes a field](#who-sees-and-changes-a-field)
- [Conditions](#conditions)
- [Derived and transformed values](#derived-and-transformed-values)
- [Live fields](#live-fields)

## Introduction

A resource's `form` function lists the fields of its create and edit pages, and its View page shows the same fields read-only unless the resource declares an [infolist](entries.md). The same fields build three other forms, where they bind to the typed keys of a struct that derives `halogen::Input` rather than to a model's columns: an [action's modal](actions.md#modals-and-input), a [schema page](panel.md#schema-pages) and the [dashboard's filters](panel.md#dashboard-filters). A resource's form takes such keys too, for its [extra inputs](resources.md#extra-inputs): the values that no column holds, such as a password typed twice. Among its fields, a form may also place [form actions](actions.md#form-actions), which run on the values it holds before they are saved, and [entries](entries.md#entries-in-forms), which show a value and write nothing.

Each field names its column as a typed value, such as `Post::title`, never as a string, and it compiles only on the column types it can edit. `Toggle::new(Post::title)` is a compile error, whose note lists the fields that take a `bool`.

The server decides what a form writes. A field adds its rules to the server's validation, and the page shows each error under its field in the server's words. It decodes its input as its column's type, so a value of any other type is an error on the field rather than a write, and the resource writes the value through the model's setter, so the model's hooks and events run. A column of a type of your own works with the fields that write any column, such as `Select` and `Hidden`, once the type implements `halogen::form::FormValue`, which decodes it from its JSON input.

A create has to give a value to every column that the model requires: each one that is neither an `Option` nor `#[default]`, nor the key or a timestamp. As the panel boots, it checks that each of those columns has a field that is required on create, has a default, or is [filled on create](#who-sees-and-changes-a-field).

This page takes the fields by what they edit, from a line of text to a list of blocks, then the layouts that arrange them, and then what any field can do: validate its value, show itself to some users only, follow conditions, transform its value, and have the server adjust the form while the user fills it in.

## Available fields

| Field | Binds to | Options of its own |
|---|---|---|
| `TextInput` | `String`, an integer, a float, a `Decimal`, an IP address or a `PasswordHash`, or an `Option` of any of them but `PasswordHash` | `email`, `password`, `revealable`, `tel`, `url`, `numeric`, `integer`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`, `prefix_action`, `suffix_action`, `default`, `default_with`, `trim`, `without_trim`, `strip_characters`; on a number or a `Decimal`, `min_value`, `max_value`, `step`, `multiple_of`, `gt`, `gte`, `lt`, `lte`; the [text rules](#validation) |
| `Textarea` | `String`, `Option<String>` | `rows`, `autosize`, `default`, `default_with`, `trim`, `without_trim`, `strip_characters`, the text rules |
| `Select` | Any column that a form writes: text, a number, `bool`, an enum, or a list such as `Json<Vec<String>>` | `options`, `option_groups`, `enum_options`, `disable_option_when`, `options_from`, `default`, `default_with`, `searchable`; on a list, `multiple`, `min_items`, `max_items`, `max_items_for_processing`; on a `bool`, `boolean` |
| `Select::relationship(Post::user_id, User::name)` | A foreign key, of the related model's key type | `searchable`, `preload`, `modify_query`, `searchable_columns`, `option_label`, `ignore_record` |
| `Select::belongs_to_many(Post::tags, Tag::name)` | No column: a `#[belongs_to_many]` relation | Those of `Select::relationship`, and `min_items`, `max_items`, `max_items_for_processing` |
| `CheckboxList` | A list | `options`, `enum_options`, `default`, `default_with`, `columns`, `bulk_toggleable`, `max_items_for_processing` |
| `CheckboxList::belongs_to_many(User::categories, Category::name)` | No column: a `#[belongs_to_many]` relation | `columns`, `bulk_toggleable`, `max_items_for_processing` |
| `Radio` | Any column that a form writes, but a list | `options`, `enum_options`, `descriptions`, `inline`, `default`, `default_with`; on a `bool`, `boolean` |
| `ToggleButtons` | Any column that a form writes | `options`, `colors`, `icons`, `grouped`, `default`, `default_with`; on a list, `multiple`; on a `bool`, `boolean` |
| `Toggle` | `bool` | `on_icon`, `off_icon`, `on_color`, `off_color`, `inline`, `default`, `default_with` |
| `Checkbox` | `bool` | `accepted`, `declined`, `default`, `default_with` |
| `DateTimePicker` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | `without_time`, `without_seconds`, `seconds`, `timezone`, `min_date`, `max_date`, `after_date`, `before_date`, `after`, `after_or_equal`, `before`, `before_or_equal`, `prefix_icon`, `suffix_icon`, `default`, `default_with` |
| `DatePicker` | Those of `DateTimePicker`, which it is without the time | Those of `DateTimePicker` |
| `TimePicker` | `civil::Time`, `Option<civil::Time>` | `without_seconds`, `seconds`, `default`, `default_with` |
| `ColorPicker` | `String`, `Option<String>` | `default`, `default_with` |
| `Hidden` | Any column that a form writes | `default`, `default_with` |
| `Hidden::fill_on_create(Post::user_id, \|user: &User\| user.id)` | Any column that a form writes | None: no page shows or sends it |
| `FileUpload` | A path, a `String`, or a list of them, or an `Option` of one | `disk`, `directory`, `visibility`, `image`, `accepted_file_types`, `max_size_kb`; on a list, `reorderable` |
| `RichEditor` | HTML in a `String`, or TipTap JSON in a `Json<Value>`, or an `Option` of one | `toolbar_buttons`, `disable_toolbar_buttons`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_visibility`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` |
| `MarkdownEditor` | `String`, `Option<String>` | `toolbar_buttons`, `disable_toolbar_buttons`, `default`, `default_with`, the text rules |
| `TagsInput` | A list of text, or with `TagsInput::separated(column, ",")` a `String` | `suggestions`, `max_items_for_processing`, `trim`, `without_trim`, `strip_characters` |
| `KeyValue` | `Json<BTreeMap<String, String>>`, or an `Option` of one | `key_label`, `value_label`, `key_placeholder`, `value_placeholder` |
| `Repeater` | A `Json<Vec<T>>` of a struct that derives `halogen::Input`, or an `Option` of one | `schema`, `item_label`, `add_action_label`, `min_items`, `max_items`, `cloneable`, `collapsible`, `collapsed`, `without_reordering`, `without_adding`, `without_deleting`, `max_items_for_processing`, `without_max_items_for_processing` |
| `Repeater::has_many(Meetup::agenda_items)` | No column: a `#[has_many]` relation | Those of `Repeater`, and `order_column` |
| `Builder` | A `Json<Vec<E>>` of an enum that derives `halogen::Blocks`, or an `Option` of one | `block`, and the options of `Repeater` but `schema` and `item_label` |

A field binds to a resource's [extra input](resources.md#extra-inputs) as it binds to a column of the input's Rust type, as `TextInput::new(StaffInput::password_confirmation)` on a `String`: the form validates the value and hands it to the resource's hooks, and never writes it.

When no field fits, a [custom field](plugins.md#custom-fields-columns-and-entries) puts a control of your own in the form. A Rust type names the control and types the props it receives, and your asset module draws it, either as a component of the panel's [renderer](renderers.md), which with `halogen-react` is a React component, or as a framework-free custom element, which every renderer hosts. Whichever draws it, the panel puts the label, the required mark, the helper text and the error around the control, and the server validates the field, evaluates its conditions and writes its value as it does a built-in field's.

## Options of every field

Whatever it edits, a field takes the same options for its label, its explanations and its place in the form:

| Option | Effect |
|---|---|
| `label("Starts")` | The words above the field, or a key of the application's [catalog](panel.md#languages), read in the request's locale. Without it, the field reads its column's name in sentence case, so `published_at` becomes "Published at". |
| `hidden_label()` | Takes the label off the screen and keeps it for screen readers. |
| `inline_label()` | Puts the label beside the input rather than above it, from the `sm` breakpoint up. A layout's `inline_label()` does it for every field it holds. |
| `without_required_mark()` | Leaves out the mark that the label of a required field shows. The field stays required. |
| `placeholder` | The text in the empty input. |
| `helper_text`, `hint`, `hint_icon`, `hint_color`, `hint_icon_tooltip` | Text under the field, and a short note at the end of the label's row, after an icon, in a color, with a tooltip on the icon. |
| `after_label(Slot::..)`, `below_content(Slot::..)` | Text or an icon after the label, and text, an icon or a count of the characters under the input. |
| `autofocus()` | Focuses the field as the page opens. When several fields ask, the first one has it. |
| `column_span(2)`, `column_span_full()`, `column_start(2)` | Place the field in the form's grid (see [Layouts](#layouts)). |

An option that shows an icon, such as `hint_icon`, `prefix_icon` or `on_icon`, takes a `halogen::Icon`: one of lucide's, such as `Icon::Globe`, or `Icon::custom("forge-anvil")`, an icon that the application's asset module registers (see [Icons](panel.md#icons)). An option that shows a color takes a `halogen::Color`, such as `Color::Info`.

Every field shares more options, each with a section of its own: its [default](#defaults), the [rules](#validation) that don't depend on text, numbers or dates, whether it is [validated as the user leaves it](#validating-as-the-user-goes), [who sees and changes](#who-sees-and-changes-a-field) the field, its [conditions](#conditions), the [transforms](#derived-and-transformed-values) of its value, and its [live hook](#live-fields). The panel sets a few defaults of every form's fields, such as whether text is trimmed, whether pickers show seconds and whether fields validate as the user leaves them, which a field's own options override (see [Form defaults](panel.md#form-defaults)).

### The required mark

The label of a field that the page requires ends with a mark, an asterisk that screen readers skip, followed by the word "required" that only they read. The mark follows what the page requires: a field that is `required()` everywhere, one that `required_on(Operation::Create)` requires on the create page alone, and one whose [condition](#conditions) or [live hook](#live-fields) requires it as the user fills the form in, which gains and loses its mark as the condition changes. The input itself carries `required`, so assistive technology announces it, while the browser leaves the check to the server. A field with a hidden label shows no mark, and `without_required_mark()` leaves it out of a field whose requirement goes without saying.

### Hints, helper text and slots

`helper_text` and `hint` take words, or a `halogen::form::Text`: `Text::markdown("Starts with `https://`")` renders Markdown, its links, emphasis, code and lists, into HTML on the server, which sanitizes it with the [rich editor's](#files-and-rich-content) allow-list before any page receives it, so the browser never renders a `<script>` or a `javascript:` link from it. A single paragraph shows as a line of text. The hint's text and icon take `hint_color`, and `hint_icon_tooltip` gives the icon a tooltip that a keyboard reaches as well as a pointer. Both the helper text and the hint describe the input to screen readers.

Slots add more beside the field, each built with `halogen::form::Slot`. `after_label` shows a slot after the label, before the hint, and `below_content` one under the input, after the helper text. `Slot::text(..)` shows words or Markdown, `Slot::icon(..)` an icon, and both take `with_icon` and `color`. `Slot::character_count()` counts the characters of the value as the user types, out of the field's `max_length` when it has one, as in "42 / 500", and turns red past it; it goes under the input alone, so `after_label(Slot::character_count())` panics as the panel builds the form. Each call adds one slot.

A post's canonical URL says, in Markdown and in the information color, that only the import sets it, with a tooltip that tells why, and its excerpt counts toward its 500 characters:

```rust
# use app::*;
use halogen::form::{Form, Section, Slot, Text, TextInput, Textarea};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Post, PostPolicy, Stage};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Textarea::new(Post::excerpt)
                .rows(3)
                .max_length(500)
                .required_if(Post::stage, Stage::Ready)
                .helper_text("The teaser under the headline, which a post needs before it's ready.")
                .below_content(Slot::character_count()),
            Section::new("Search engines").collapsed().schema((TextInput::new(Post::canonical_url)
                .label("Canonical URL")
                .url()
                .disabled()
                .hint(Text::markdown("Set on **import**"))
                .hint_color(Color::Info)
                .hint_icon(Icon::Lock)
                .hint_icon_tooltip("An imported post points search engines at the address where it first ran."),)),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

### Actions beside a field

A field can carry [form actions](actions.md#form-actions), which run on the form's values as they stand, before any save. Where an action sits decides how it looks, and its kind decides where it runs:

- `hint_action::<A>()` places a server action at the end of the label's row, as The Forge's Settings page sends a test email beside its contact address. `hint_client_action` places there an action that the browser runs alone, such as "Generate from name" beside a slug, or a copy to the clipboard.
- `prefix_action` and `suffix_action` place server actions inside a `TextInput`'s box, before or after the input, and `prefix_client_action` and `suffix_client_action` browser ones.

An action shows while its field does. A category's slug takes its name's slug again on demand, and an admin regenerates a staff member's API token and copies it:

```rust
# use app::*;
use halogen::Icon;
use halogen::action::ClientAction;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::actions::RegenerateApiToken;
use crate::models::{Category, CategoryPolicy, User, UserPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, record_title_attribute = Category::name)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            // After a rename, the editor asks for the name's slug again.
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .hint_client_action(ClientAction::set(
                    "Generate from name",
                    Category::slug,
                    Category::name,
                    Derive::Slug,
                ))
                .required()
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
            // The server makes the token; the browser copies it.
            TextInput::new(User::api_token)
                .label("API token")
                .visible_to(UserPolicy::manage_api_tokens)
                .min_length(32)
                .max_length(255)
                .suffix_action::<RegenerateApiToken>()
                .suffix_client_action(ClientAction::copy("Copy", User::api_token).icon(Icon::Copy)),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

## Defaults

A field that the table above lists with `default` opens the create page with a value, unless the page's URL [fills the field](resources.md#linking-to-a-resources-pages), and a create writes that value when its input leaves the field out. `default(value)` gives the same value to everyone, as a new post starts as a draft. `default_with(|user: &User| ..)` computes it as the create page opens, from the user who opens it and from anything else that the moment knows, such as the time; the closure takes the panel's user type, and returns any value that the column takes, so `None` leaves an `Option` column empty. The user may still change it. A value that isn't the user's to choose, such as a post's author, belongs to [`Hidden::fill_on_create`](#who-sees-and-changes-a-field) instead, which no page shows.

The Forge's newsletter goes out on Monday mornings, so a new issue starts scheduled for 08:00 on the next Monday, in the newsletter's time zone:

```rust
# use app::*;
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, Weekday};

use crate::models::{Issue, IssuePolicy, User};

/// The time zone that the newsletter goes out in.
const SEND_ZONE: &str = "Asia/Ho_Chi_Minh";

/// 08:00 on the Monday after today, in the newsletter's time zone.
fn next_monday_morning() -> Option<Timestamp> {
    let zone = TimeZone::get(SEND_ZONE).ok()?;
    let today = laravel::now().timestamp().to_zoned_datetime(zone.clone()).date();
    let monday = today.nth_weekday(1, Weekday::Monday).ok()?;
    Some(monday.at(8, 0, 0, 0).to_zoned_datetime(zone).ok()?.timestamp())
}

#[halogen::resource(model = Issue, policy = IssuePolicy, record_title_attribute = Issue::subject)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::subject).required().max_length(150),
            DateTimePicker::new(Issue::send_at)
                .label("Send at")
                .timezone(SEND_ZONE)
                .default_with(|_: &User| next_monday_morning()),
        ))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject).searchable(),))
    }
}
# fn main() {}
```

A value that the column doesn't take, from `default` or from `default_with`, is a server error as the create page opens, and a closure of another user type is one as well.

## Text

`TextInput` takes one line. `email()`, `tel()` and `url()` make it an input of that kind, whose format the server checks, and `password()` masks what the user types. On a text column, `numeric()` and `integer()` require a number that the column keeps as text.

A number column gets a number input, and a column of any Rust integer type, from `i8` to `u64` and `usize`, asks for a whole number. Its bounds are written in the column's own number type, as `min_value(1)` on an `i32` column or `min_value(0.5)` on an `f64` one. `multiple_of` has the server check a step, while `step` only sets the browser's arrows, and `gt`, `gte`, `lt` and `lte` compare the number with another number field's. JavaScript holds integers exactly only up to 2<sup>53</sup>, so a larger one, such as a big `u64` key, reaches the browser as text, and every field and filter reads it back in either form.

A `laravel::numeric::Decimal` column, such as a price, asks for text that reads as a number and sends its digits as the user typed them, so that no float rounds them on the way. Its value travels as text, such as `"19.99"`, its bounds and step are written as `f64`, as in `min_value(0.01)`, and a table column shows it in a currency with [`money("EUR")`](columns.md#text-columns). An `IpAddr` column requires an IP address of either version, and an `Ipv4Addr` or `Ipv6Addr` column one of its own version, without an option.

A `PasswordHash` column always takes a password input. The column's setter hashes the plaintext, and the input never shows what the record holds. The edit page writes no blank password, so a user who leaves the input empty keeps the current one, and `revealable()` adds a button that shows what was typed. Each of these options compiles only where it means something: `revealable` after `password()`, and the number options on a number or `Decimal` column.

`Textarea` takes several lines. `rows(3)` sets how many show, and `autosize()` grows it with its text, so that it never scrolls. `TextInput`, `Textarea` and `MarkdownEditor` take the text rules of [Validation](#validation).

A venue's form uses most of the text options, and a post's excerpt grows as the writer types and counts its characters:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Form, Select, Slot, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy, Stage, Venue, VenuePolicy};

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.columns(2).components((
            TextInput::new(Venue::name).required().max_length(255),
            TextInput::new(Venue::capacity).required().min_value(1).suffix("seats"),
            // A Vietnamese postcode is six digits, which the column keeps as text.
            TextInput::new(Venue::postal_code).integer().length(6),
            // The Forge holds its meetups in three countries.
            TextInput::new(Venue::country_code)
                .label("Country")
                .required()
                .alpha()
                .length(2)
                .one_of(["VN", "SG", "TH"])
                .helper_text("VN, SG or TH."),
            TextInput::new(Venue::phone).tel().max_length(30),
            TextInput::new(Venue::website).url().prefix_icon(Icon::Globe).max_length(255),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name).sortable().searchable(),))
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Select::new(Post::stage).enum_options().default(Stage::Draft),
            // The teaser under the headline, which a post needs before it's ready.
            Textarea::new(Post::excerpt)
                .rows(3)
                .autosize()
                .max_length(500)
                .required_if(Post::stage, Stage::Ready)
                .below_content(Slot::character_count()),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

### Trimming and stripping

People paste text with stray spaces around it. `TextInput`, `Textarea` and `TagsInput` trim the whitespace at the start and end of their text, and of each tag, on the server before the form validates it. A title of spaces alone is therefore no title, so `required` fails on it, and the spaces around a pasted headline or address never reach the database. The text that is left empty on an `Option` column is stored as `None`, as an empty input is. The Forge's post titles and subscribers' addresses are trimmed this way, with no option.

`without_trim()` keeps the whitespace of one field, for text where it means something, and `trim()` trims a field in a panel whose [form defaults](panel.md#form-defaults) turn trimming off. A password is never trimmed, since its spaces are part of it. `strip_characters([",", " "])` removes the characters it lists wherever they appear in the text, before the trim, as for a number that the user types with separators; each call adds to the characters of the ones before. Both happen before the field's [`dehydrate_state`](#derived-and-transformed-values) and its rules, so the rules check the cleaned text.

## Choices

`Select`, `Radio`, `CheckboxList` and `ToggleButtons` choose among options. The server accepts no value outside a field's options, and an option whose value the column's type can't hold panics as the panel builds the form, so a mistyped option stops the boot.

An enum column offers its variants with `enum_options()` once the enum derives `halogen::HasLabel` and `halogen::HasOptions`. A variant's label is its `#[label("..")]`, as The Forge's `Amenity::Wifi` reads "Wi-Fi", or else its name in sentence case, and the field writes the variant's serde name. Three more derives give each variant what a choice can show: `halogen::HasColor` a `halogen::Color` with `#[color(..)]`, `halogen::HasIcon` a `halogen::Icon` with `#[icon(..)]`, and `halogen::HasDescription` a description with `#[description("..")]`. Who may read a post is one of three choices:

```rust
use serde::{Deserialize, Serialize};

/// Who may read a published post on the website.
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
    halogen::HasDescription,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    #[color(Success)]
    #[icon(Globe)]
    #[description("Anyone on the website.")]
    Public,
    #[color(Info)]
    #[icon(Users)]
    #[description("Readers who are signed in.")]
    Members,
    #[color(Gray)]
    #[icon(Lock)]
    #[description("Only the staff.")]
    Private,
}
# fn main() {}
```

`Visibility::options()` lists the variants with their labels, for `ToggleButtons::options`, a table column's `labels` or a filter's `options`. `HasColor` and `HasIcon` need a color and an icon on every variant, while `HasDescription` leaves a variant without `#[description]` undescribed. `Visibility::colors()`, `Visibility::icons()` and `Visibility::descriptions()` list them in the variants' order: the colors and icons for toggle buttons, badges and icons, and the descriptions for a radio. A value then looks the same on its form's buttons, in the list and on its View page, as a post's stage does. A builder takes these lists rather than reading the enum's traits itself, because Rust has no specialization that could tell an enum that derives them from one that doesn't.

The choice fields share a few options. On a `bool` column, `boolean()` offers "Yes" and "No". `option_groups` files options under headings, and `disable_option_when` shows options that neither the user nor a write may choose. On a list column, `multiple()` takes several options, between `min_items` and `max_items` of them. A write that sends a multiple select, a checkbox list or a tags input more than 500 values is a `422` on the field before a single value is read; `max_items_for_processing` moves that cap and `without_max_items_for_processing()` lifts it.

Each field also shows its options in its own way. A `Radio` explains each option under it with `descriptions`, and `inline()` sets the options in a row. `ToggleButtons` shows them as buttons with `icons` and `colors`, and `grouped()` joins the buttons into one control. `Toggle` switches a `bool` on and off, with `on_icon`, `off_icon`, `on_color` and `off_color`. `Checkbox` checks a `bool`: `accepted()` requires it checked, as terms are, and `declined()` requires it unchecked.

A meetup's form chooses its kind, its level, its languages and its audiences:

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
                .colors(MeetupKind::colors())
                .icons(MeetupKind::icons())
                .default(MeetupKind::Talk)
                .grouped(),
            // A masterclass is by invitation, so the form shows the level without offering it.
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

A select's options can follow the rest of the form. `options_from(Post::category_id, subcategories)` loads them from an async function of another field's value, as a post's subcategory follows its category, and `options_from((Booking::venue_id, Booking::floor), rooms)` from a function of a tuple of up to four fields' values, such as `|(venue, floor): (i64, i32)| async move { .. }`. The function runs on the server, so it may query the database. It isn't called while a parent has no value, which leaves the select without options. A moment after a parent's value changes, the page loads the options again and drops a choice that they don't include, and a write may choose only among the options of the parent values that it writes. A post's form chooses its stage, its subcategory, its readers and whether it takes comments:

```rust
# use app::*;
use halogen::form::{Checkbox, Form, Radio, Select, ToggleButtons};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasDescription, HasIcon, HasOptions};

use crate::models::{Category, Post, PostPolicy, Stage, Visibility};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            ToggleButtons::new(Post::stage)
                .options(Stage::options())
                .colors(Stage::colors())
                .icons(Stage::icons())
                .default(Stage::Draft)
                .grouped(),
            Select::relationship(Post::category_id, Category::name).label("Category"),
            Select::new(Post::subcategory_id)
                .label("Subcategory")
                .options_from(Post::category_id, subcategories),
            Radio::new(Post::visibility)
                .enum_options()
                .descriptions(Visibility::descriptions())
                .default(Visibility::Public)
                .inline(),
            Radio::new(Post::comments_enabled).boolean().default(true).label("Comments"),
            Checkbox::new(Post::featured).helper_text("Pin the post to the top of the home page."),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}

/// The sections under `category`, by name.
async fn subcategories(category: i64) -> laravel::Result<impl IntoIterator<Item = (i64, String)>> {
    let children = Category::query()
        .filter(Category::parent_id.eq(category))
        .order_by(Category::name.asc())
        .get()
        .await?;
    Ok(children.into_iter().map(|child| (child.id, child.name)))
}
# fn main() {}
```

## Relationships

`Select::relationship(Post::user_id, User::name)` chooses a related record for a foreign key and labels each option by a text column of the related model. The column holds the related model's key, or an `Option` of it, so a column of another type, such as `Post::title`, doesn't compile. In a resource's form, the panel fails to boot unless one of the model's `#[belongs_to]` relations keeps its key in that column; an action's input has no relations, and chooses a record for any column of the key's type.

The options come from the panel's resource of the related model, and the panel fails to boot without one. The select offers only the records within that resource's `query` scope, and only to a user whom its `view_any` allows, and a write that chooses any other record is an error on the field.

`Select::belongs_to_many(Post::tags, Tag::name)` and `CheckboxList::belongs_to_many(User::categories, Category::name)` choose several records of a `#[belongs_to_many]` relation, which the save syncs within its transaction. The checkbox list shows the first 50 records by title. Their writes have the 500-value cap of the other list inputs, drop repeated keys, and check the added keys in a single query.

A relationship select loads its first options when it opens, or with `preload()` as soon as it shows, which suits a magazine's handful of categories. As the user types, it searches the related records on the server by its title column, or by the columns of `searchable_columns`. `modify_query` narrows both the options and what a write may choose. `option_label` labels each option from its whole record, and `ignore_record()` leaves out the record being edited, since a category can't be its own parent. A read-only select shows the related record's title, as a post's edit page shows its author while the create page leaves the author to `Hidden::fill_on_create`:

```rust
# use app::*;
use halogen::form::{Form, Hidden, Operation, Select, TextInput, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Post, PostPolicy, Tag, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            // Whoever creates a post writes it, and its edit page shows whose it is.
            Hidden::fill_on_create(Post::user_id, |user: &User| user.id),
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .hidden_on(Operation::Create)
                .read_only(),
            TextInput::new(Post::title).required().max_length(255),
            Select::relationship(Post::category_id, Category::name).label("Category").preload(),
            Select::belongs_to_many(Post::tags, Tag::name),
            // Editors choose the reviewer among the verified staff, found by name or email.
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

## Dates and times

`DateTimePicker` reads and shows an instant in the [panel's time zone](panel.md#time-zones), names that zone beside its input, and stores the instant in UTC. `timezone("Asia/Ho_Chi_Minh")` gives one picker a zone of its own, by its IANA name; a name that the zone database doesn't know panics as the panel builds the form.

A day and a wall time have no zone. A `civil::DateTime` column gets a wall time from the picker, a date and a time of day that no time zone moves, and a `civil::Date` column gets a day. `DatePicker` picks a day too: it is `DateTimePicker` with `without_time()`. A day picked for a `Timestamp` column is stored as its midnight UTC, so that it reads the same in every zone, and one picked for a `civil::DateTime` column as its midnight. `timezone` on a `civil::Date` or `civil::DateTime` column therefore panics as the panel builds the form.

`min_date` and `max_date` bound the days that the picker offers, and the server holds a save to the same bounds. It takes an instant's day in the picker's zone and a wall time's day as it stands, and a picker without the time compares the day it picked. `after_date(Date::Now)` and `before_date(Date::Now)` require a moment after or before the one at which the server validates, and `Date::Today` a day after or before today in the picker's zone, which suits a time to come, such as a newsletter's send time. The server reads the time through Laravel for Rust's clock, so a test that travels in time moves it too. `after`, `after_or_equal`, `before` and `before_or_equal` have the server compare the value with another date field's. For a `civil::Time` column, `TimePicker` picks a time of day.

A `DateTimePicker` and a `TimePicker` show the seconds unless the panel's [form defaults](panel.md#form-defaults) leave them out. `without_seconds()` leaves them out of one picker, and `seconds()` shows them on one picker of a panel that leaves them out; without the seconds, the time that the picker writes has none. The Forge's panel sets every picker to the minute with `FormDefaults::new().without_seconds()`, since its posts, meetups, agenda slots and issues are scheduled to the minute.

Every Forge meetup happens on Hanoi time, so its pickers keep to Hanoi's zone even for an organiser who works from elsewhere, and a post is published no earlier than the day the magazine was founded:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{DatePicker, DateTimePicker, Form, Group, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::time::civil;

use crate::models::{Meetup, MeetupPolicy, Post, PostPolicy};

/// Meetups run on Hanoi time, whatever the organiser's own zone.
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

/// The day The Forge first went out.
const FOUNDED_ON: civil::Date = civil::date(2019, 4, 1);

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((Group::new().columns(2).schema((
            DateTimePicker::new(Meetup::starts_at)
                .required()
                .timezone(TIMEZONE)
                .prefix_icon(Icon::Clock),
            DateTimePicker::new(Meetup::ends_at).timezone(TIMEZONE).after(Meetup::starts_at),
            DateTimePicker::new(Meetup::registration_closes_at)
                .timezone(TIMEZONE)
                .before_or_equal(Meetup::starts_at)
                .helper_text("Registration closes by the start."),
        )),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::starts_at).date_time().sortable(),))
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            DateTimePicker::new(Post::published_at).min_date(FOUNDED_ON),
            DatePicker::new(Post::expires_on).helper_text("The last day the post is shown."),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

## Files and rich content

A `FileUpload` sends each file as soon as the user picks it, to `{panel}/uploads`. That request validates the file by the field's rules, `image`, `accepted_file_types` and `max_size_kb`, keeps it on the panel's [files disk](panel.md#requests-and-writes) for a day, and answers with a token bound to the session, which the form submits in the file's place. The save copies each upload to the field's disk and directory within its transaction and, once the transaction commits, deletes the upload and every file that the save took off the record. A save accepts only those tokens, `null`, and the paths that the record already holds, so another record's path or a forged token is a `422`.

The edit and View pages preview the files, and those on a private disk through signed URLs that last 30 minutes. The disk named `public` is public and every other disk private, unless `visibility(FileVisibility::Public)` or `FileVisibility::Private` says otherwise. On a list column, a `FileUpload` takes several files, and `reorderable()` lets the user put them in order, as a venue's photos are, whose first one leads on the website.

A `RichEditor` is a TipTap editor that writes HTML to a text column, or TipTap's JSON document to a `Json<Value>` column. The server sanitizes every save against the elements, attributes and URL schemes that the editor writes, whatever the browser sends, so a `<script>`, an `onerror` attribute or a `javascript:` link never reaches the database. The same allow-list sanitizes the Markdown of a field's [hint, helper text and slots](#hints-helper-text-and-slots). Its images upload as a `FileUpload`'s files do, as images of up to 12 MB on the default disk unless the `file_attachments_*` options say otherwise, and the content keeps each image's path in `data-id`. A save rejects an ID that is neither an upload of the field nor an image that the record already holds, and deletes the images that it removed from the content.

A `MarkdownEditor` stores the Markdown as written, raw HTML included. Its preview renders it with marked and sanitizes the HTML with DOMPurify; wherever your application renders it, sanitize it too.

`toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])` lays out an editor's toolbar as groups of buttons, and `disable_toolbar_buttons` takes buttons off the default toolbar. A `MarkdownEditor` takes `MarkdownEditorTool`s.

A post keeps its body's images and its licensed cover private, while a meetup's blurb and slides appear on the website:

```rust
# use app::*;
use halogen::form::{Checkbox, FileUpload, FileVisibility, Form, RichEditor, RichEditorTool, TextInput, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Meetup, MeetupPolicy, Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            // The title is the page's `h1`, and the images stay on the private `local` disk.
            RichEditor::new(Post::content)
                .disable_toolbar_buttons(&[RichEditorTool::H1])
                .file_attachments_disk("local")
                .file_attachments_directory("posts")
                .file_attachments_accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                .file_attachments_max_size_kb(4_096)
                .column_span_full(),
            // The magazine licenses its covers, so they stay private, and their previews are signed.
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

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            // The blurb is TipTap's JSON, and the website shows its images by their public URLs.
            RichEditor::new(Meetup::description)
                .toolbar_buttons(&[
                    &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                    &[RichEditorTool::BulletList],
                    &[RichEditorTool::AttachFiles],
                ])
                .file_attachments_disk("public")
                .file_attachments_directory("meetups")
                .file_attachments_visibility(FileVisibility::Public)
                .column_span_full(),
            FileUpload::new(Meetup::slides)
                .disk("public")
                .directory("slides")
                .accepted_file_types(["application/pdf"])
                .helper_text("The speakers' decks, after the meetup."),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}
# fn main() {}
```

## Lists and blocks

A `Repeater` edits a list of items, each of which fills a small form of its own. It binds to a `Json<Vec<T>>` column of a struct that derives `halogen::Input`, and the item form's fields take the struct's typed keys, such as `Speaker::name`. The server validates each item by its form's rules, with the item's own values in its conditions, and reports an item's errors under its path, such as `speakers.0.name`. An item form holds only fields that need nothing beyond the item, so the boot fails on a `unique`, file, relationship or `options_from` field, a `visible_to`, `editable_by` or live field, a has-many repeater, or a form action inside one.

`Repeater::has_many(Meetup::agenda_items)` edits the records of a `#[has_many]` relation rather than a JSON column. The save writes them after the record, within its transaction and through the related model's setters: an item that carries a record's key updates that record, an item without one creates a record, and a record that the items leave out is deleted, unless the repeater is `without_deleting()`. The policy of the related model's resource authorizes each of these writes, and a denial rolls back the whole save. `order_column` keeps the items' order in an integer column. A has-many repeater suits a few records that only make sense with their owner; for many records, or for records with a table and actions of their own, use a [relation manager](resources.md#relation-managers).

```rust
# use app::*;
use halogen::form::{Form, Repeater, TextInput, TimePicker, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{AgendaItem, Meetup, MeetupPolicy, Speaker};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            // A guest speaker has no account, and a keynote speaker leaves an email.
            Repeater::new(Meetup::speakers)
                .schema(|speaker: Form<Speaker>| {
                    speaker.columns(2).components((
                        TextInput::new(Speaker::name).required().max_length(100),
                        TextInput::new(Speaker::topic).required().max_length(255),
                        TextInput::new(Speaker::minutes).required().min_value(5).max_value(120),
                        TextInput::new(Speaker::github)
                            .label("GitHub")
                            .alpha_dash()
                            .max_length(39)
                            .prefix("github.com/"),
                        Toggle::new(Speaker::keynote),
                        TextInput::new(Speaker::email).email().required_if_accepted(Speaker::keynote),
                    ))
                })
                .item_label(Speaker::name)
                .add_action_label("Add speaker")
                .max_items(8)
                .cloneable()
                .collapsible(),
            // Each slot of the agenda is a record, which the meetup's save writes in order.
            Repeater::has_many(Meetup::agenda_items)
                .schema(|slot: Form<AgendaItem>| {
                    slot.columns(3).components((
                        TextInput::new(AgendaItem::title).required().max_length(255),
                        TimePicker::new(AgendaItem::starts_at).required(),
                        TextInput::new(AgendaItem::minutes).min_value(5).max_value(240),
                    ))
                })
                .label("Agenda")
                .item_label(AgendaItem::title)
                .add_action_label("Add slot")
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

A repeater or a builder processes at most 500 items. Past that, a save that submits the list, or an edit page that loads it, fails with a `413` before a single item is validated. `max_items_for_processing` sets another limit and `without_max_items_for_processing()` removes it. Neither is `max_items`, a validation rule that the user sees as an error on the field.

A `Builder` composes a list from blocks of several types. It binds to a `Json<Vec<E>>` column of an enum that derives `halogen::Blocks`, with `#[serde(tag = "type", content = "data")]`, whose variants each hold a struct that derives `halogen::Input`. `block` declares one type of block with its form, which takes only the fields of that variant's struct. The server validates each block as it does a repeater's item, and reports its errors under a path such as `sections.0.data.title`. A newsletter issue is made of headings, stories and sponsors:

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
                        Textarea::new(SponsorBlock::blurb).required().max_length(300).column_span_full(),
                    ))
                })
                .add_action_label("Add a section")
                .max_items(20)
                .cloneable()
                .collapsed(),
        ))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject).searchable(),))
    }
}
# fn main() {}
```

Two lighter fields edit lists of text. `TagsInput` takes short texts, with `suggestions` that the user may go beyond, and `TagsInput::separated(Meetup::keywords, ",")` keeps them joined in a `String`. `KeyValue` takes pairs of text, with `key_label`, `value_label` and a placeholder for each:

```rust
# use app::*;
use halogen::form::{Form, KeyValue, TagsInput, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Meetup, MeetupPolicy, Venue, VenuePolicy};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            TagsInput::new(Meetup::topics).suggestions(["rust", "laravel", "react", "postgres", "ai"]),
            TagsInput::separated(Meetup::keywords, ",").helper_text("The event page's meta keywords."),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required().max_length(255),
            KeyValue::new(Venue::details)
                .key_label("Detail")
                .value_label("Value")
                .key_placeholder("Door code")
                .value_placeholder("2468#")
                .helper_text("What organisers need on the night: the Wi-Fi, the door code, a contact."),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name).sortable().searchable(),))
    }
}
# fn main() {}
```

## Layouts

A layout arranges the components it holds and writes nothing of its own. Its fields are validated and written as the form's own, and a layout that a page or a condition hides takes its fields with it. `form.components((..))` and a layout's `schema((..))` take a tuple of up to 32 components, or an array or a `Vec` of one type, and a long form calls `components` again to add more. A field bound to another model's column doesn't compile, and the error points at that field rather than at the whole list.

| Layout | How it shows its components |
|---|---|
| `Form::columns(2)` | In the form's own grid, each in one column unless `column_span` or `column_span_full` widens it. |
| `Section::new("Publishing")` | Under a heading, with a `description`, and `collapsible` or `collapsed`. With `lazy`, a View page loads the section's entries once it scrolls into view, and with `footer_actions([SaveSectionAction])`, the edit page [saves it alone](#saving-a-section-alone). |
| `Grid::new()` | In a grid of two columns from `sm` up, of `columns(3)`, or of `Breakpoints` whose count follows the screen's width. |
| `Fieldset::new("Address")` | Inside a border with a legend, in two columns from `sm` up unless `columns` sets another count, or unframed with `without_border()`. |
| `Group::new()` | Without a frame, in one column or in `columns(2)`, most often so that a single condition shows and hides them together. |
| `Callout::new("..")` | None: it is a notice among the fields, with a `description`, and either a `status` that sets its color and icon or a `color` and an `icon` of its own. |
| `Actions::new().add::<LocateOnMap>()` | None: it holds [form actions](actions.md#form-actions) in a row among the fields, for actions that belong to no single field, such as "Locate on map" under a venue's address; `add_client` adds one that the browser runs alone. |
| `Tabs::new().tab(Tab::new("Profile").icon(..).schema(..))` | One tab at a time, with the open tab kept in the `?tab=` query string, and with `vertical()` the list of tabs at their side. After a failed save, a tab shows its count of errors, which screen readers hear with its label, as "Profile, 1 error". |
| `Wizard::new().step(Step::new("Compose").description(..).schema(..))` | One step at a time, with the step kept in `?step=`, and the form submitted from the last one. When a save's errors belong to an earlier step, the wizard goes back to it. |

Every layout takes the grid options `column_span`, `column_span_full` and `column_start`. `Section`, `Grid`, `Fieldset`, `Group` and `Tabs` take `inline_label()`, which sets the label of each field they hold beside its input from the `sm` breakpoint up, in a third of the row, with the input, its helper text and its error in the other two thirds. Below `sm`, the labels go back above their inputs, so a phone keeps the whole width for the input. A short form of settings reads best this way, as The Forge's Settings page lays out its publication's name, tagline and contact address.

A post's form sets its stage and tags side by side from `md` up and folds its publishing and its search settings into sections, and a venue's address sits in a fieldset with the action that finds it on the map:

```rust
# use app::*;
use halogen::form::{
    Actions, Breakpoints, DateTimePicker, Derive, Fieldset, Form, Grid, Section, Select, Text, TextInput, Toggle, field,
};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon};

use crate::admin::actions::LocateOnMap;
use crate::models::{Post, PostPolicy, Stage, Tag, Venue, VenuePolicy};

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
            Section::new("Search engines").collapsed().schema((
                TextInput::new(Post::seo_title)
                    .label("SEO title")
                    .derive_from(Post::title, Derive::Copy)
                    .max_length(255),
                TextInput::new(Post::canonical_url)
                    .label("Canonical URL")
                    .url()
                    .disabled()
                    .hint(Text::markdown("Set on **import**"))
                    .hint_icon(Icon::Lock),
            )),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.columns(2).components((
            TextInput::new(Venue::name).required().max_length(255),
            TextInput::new(Venue::capacity).required().min_value(1).suffix("seats"),
            Fieldset::new("Address").columns(2).column_span_full().schema((
                TextInput::new(Venue::address).required().max_length(255).column_span_full(),
                TextInput::new(Venue::city).required().max_length(100),
                TextInput::new(Venue::country_code).label("Country").required().length(2),
                // Pins the venue on the map from its address, which the organiser then adjusts.
                Actions::new().add::<LocateOnMap>(),
            )),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name).sortable().searchable(),))
    }
}
# fn main() {}
```

A `Wizard`'s "Next" sends the step's fields to the form's own `store` or `update` route as a [Precognition](https://laravel.com/docs/precognition) request: the server authorizes it as it would the save, validates only those fields, and stops before it writes. Precognition requests are throttled to 60 a minute per user. A form with a wizard shows its buttons in the wizard's last step rather than in the [sticky bar](resources.md#saving-the-form) of the other forms. An editor composes a newsletter issue, then schedules it for a time to come:

```rust
# use app::*;
use halogen::form::{
    Callout, Date, DateTimePicker, Form, MarkdownEditor, MarkdownEditorTool, Operation, Select, Step, TextInput,
    Wizard, field,
};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Status};

use crate::models::{Issue, IssuePolicy, IssueStatus};

#[halogen::resource(model = Issue, policy = IssuePolicy, record_title_attribute = Issue::subject)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((Wizard::new()
            .step(
                Step::new("Compose")
                    .description("The subject line and the editor's note.")
                    .icon(Icon::PenLine)
                    .schema((
                        TextInput::new(Issue::number)
                            .required()
                            .min_value(1)
                            .unique()
                            .disabled_on(Operation::Edit),
                        TextInput::new(Issue::subject).required().max_length(150),
                        // Email clients mangle tables.
                        MarkdownEditor::new(Issue::intro)
                            .label("Editor's note")
                            .disable_toolbar_buttons(&[MarkdownEditorTool::Table])
                            .max_length(2_000),
                    )),
            )
            .step(
                Step::new("Schedule")
                    .description("When the issue goes out.")
                    .icon(Icon::CalendarClock)
                    .schema((
                        Callout::new("Issues go out on Hanoi time")
                            .description("The send time is Asia/Ho_Chi_Minh, whatever your own time zone.")
                            .status(Status::Warning),
                        Select::new(Issue::status)
                            .options([(IssueStatus::Draft, "Draft"), (IssueStatus::Scheduled, "Scheduled")])
                            .required()
                            .default(IssueStatus::Draft),
                        DateTimePicker::new(Issue::send_at)
                            .label("Send at")
                            .timezone("Asia/Ho_Chi_Minh")
                            .after_date(Date::Now)
                            .visible_when(field(Issue::status).eq("scheduled"))
                            .required_when(field(Issue::status).eq("scheduled")),
                    )),
            ),))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject).searchable(),))
    }
}
# fn main() {}
```

### Saving a section alone

On the edit page, a section whose `footer_actions` hold `SaveSectionAction` shows a Save button under its fields. The button sends the section's fields alone, with the version that the page opened at, through the same update as the page's own save: the same policy, validation, hooks, [version check](resources.md#stale-saves) and toast. The other fields keep the user's changes in the form, unsaved, and the page stays on the record. A staff member's settings read down a list of tabs, and a new password, typed twice, saves on its own while the changes to the profile wait:

```rust
# use app::*;
use halogen::Icon;
use halogen::action::SaveSectionAction;
use halogen::form::{Form, Operation, Section, Tab, Tabs, TextInput, Textarea};
use halogen::table::{Table, TextColumn};
use serde::{Deserialize, Serialize};

use crate::models::{User, UserPolicy};

/// What the staff form asks besides the user's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct StaffInput {
    /// The new password typed again, which nothing stores.
    #[serde(default)]
    pub password_confirmation: String,
}

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    input = StaffInput,
    slug = "staff",
    record_title_attribute = User::name
)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((Tabs::new()
            .vertical()
            .tab(Tab::new("Profile").icon(Icon::User).schema((
                TextInput::new(User::name).required().max_length(255),
                TextInput::new(User::email).email().required().unique(),
                Textarea::new(User::bio).rows(3).max_length(500),
            )))
            .tab(Tab::new("Security").icon(Icon::KeyRound).schema((Section::new("Password")
                .description("Leave it blank to keep the current one.")
                .footer_actions([SaveSectionAction])
                .schema((
                    TextInput::new(User::password)
                        .password()
                        .revealable()
                        .required_on(Operation::Create)
                        .min_length(8)
                        .confirmed(),
                    TextInput::new(StaffInput::password_confirmation)
                        .label("Confirm password")
                        .password(),
                )),))),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

## Validation

Every rule of a field runs on the server, in Laravel for Rust's validator:

| Rules | What they check |
|---|---|
| `required()`, `required_on(Operation::Create)` | That the field has a value, on every page or on one. Text that is only whitespace has no value once the field [trims](#trimming-and-stripping) it. |
| `required_if(Post::stage, Stage::Ready)`, `required_unless`, `required_with(Post::title)`, `required_without`, `required_if_accepted(Speaker::keynote)` | That the field has a value while another field equals a value, doesn't, has a value, has none, or is switched on, as Laravel's rules of those names do. Each is a [condition](#conditions) that the browser evaluates too, so the field's [mark](#the-required-mark) shows as the other field changes; `required_if` and `required_unless` type the value by the column, and `required_if_accepted` takes a `bool` column. Calls add up, and any one of them requires the field. |
| `unique()`, `unique_where(\|rule\| ..)` | That no other row of the model's table, on its connection, holds the value, leaving out the record being edited. `unique_where` narrows the rows it compares through laravel-rust's `Unique` builder. |
| `exists_in(Category::id)`, `exists_in_where(Category::id, \|rule\| ..)` | That some row of another model's table holds the value in that column, which the column's type checks at compile time. `exists_in_where` narrows the rows through laravel-rust's `Exists` builder, as in `\|rule\| rule.filter(Category::parent_id.is_null())`. A field that chooses a related record does better as a [relationship select](#relationships), which offers only the records that the user may choose. |
| `min_length`, `max_length`, `length`, `regex`, `not_regex`, `alpha`, `alpha_num`, `alpha_dash`, `ascii`, `uuid`, `ulid`, `ip`, `ipv4`, `ipv6`, `mac_address`, `json`, `hex_color`, `one_of`, `not_one_of` | The length of the text, its shape, or its value. |
| `starts_with(["https://"])`, `ends_with`, `doesnt_start_with`, `doesnt_end_with` | That the text starts or ends with one of the values, or with none of them. |
| `confirmed()`, `same(User::email)`, `different(User::email)`, `prohibited()`, `prohibited_if`, `prohibited_unless`, `prohibits` | The value against the values of other fields, each named by its typed column; `confirmed()` compares `password` with the `password_confirmation` field, which is most often an [extra input](resources.md#extra-inputs) of the resource. Numbers and dates compare in their own ways (see [Text](#text) and [Dates and times](#dates-and-times)). |
| `rule(Rule::lowercase())` | Whatever another `laravel::validation::Rule` checks. |

`validation_attribute("stream address")` names the field in its messages, and `validation_message(RuleKind::Unique, "..")` rewords one kind of rule. A `regex` or `not_regex` pattern that doesn't compile stops the panel's boot. Rules that need the acting user or the record go in the resource's [`rules`](resources.md#rules-that-need-the-user).

Every form of the panel turns the browser's own validation off, so the user never meets its bubbles in the browser's words and language. The server's errors show under their fields, each linked to its input for screen readers, and the page moves the focus to the first one. To spare the user a round trip, the browser still knows a field's `required`, its length limits, its `pattern`, a number's bounds and step, and the input types, which assistive technology announces and which mobile keyboards follow. A `regex` reaches the browser as a pattern compiled with JavaScript's `v` flag, so anchor the pattern and escape a `-` that ends a character class. While a save is on its way, its button shows a spinner over its label, keeps its width, and stays focused but disabled, so the form can't submit twice.

No two top-level categories of The Forge share a name, a category's slug keeps clear of the website's own paths, and a staff member types a password twice, in a confirmation that no column stores:

```rust
# use app::*;
use halogen::form::{Form, Operation, RuleKind, TextInput};
use halogen::table::{Table, TextColumn};
use serde::{Deserialize, Serialize};

use crate::models::{Category, CategoryPolicy, User, UserPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, record_title_attribute = Category::name)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            // Sections under different parents may share a name; top-level ones may not.
            TextInput::new(Category::name)
                .required()
                .max_length(255)
                .unique_where(|rule| rule.filter(Category::parent_id.is_null()))
                .validation_message(RuleKind::Unique, "A top-level category already has this :attribute."),
            TextInput::new(Category::slug)
                .prefix("/categories/")
                .required()
                .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
                .not_one_of(["feed", "search", "admin"])
                .unique()
                .live_validation(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name).sortable().searchable(),))
    }
}

/// What the staff form asks besides the user's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct StaffInput {
    /// The new password typed again, which nothing stores.
    #[serde(default)]
    pub password_confirmation: String,
}

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    input = StaffInput,
    slug = "staff",
    record_title_attribute = User::name
)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique().live_validation(),
            TextInput::new(User::password)
                .password()
                .revealable()
                .required_on(Operation::Create)
                .min_length(8)
                .confirmed(),
            TextInput::new(StaffInput::password_confirmation)
                .label("Confirm password")
                .password(),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

### Validating as the user goes

A field with `live_validation()` asks the server about its value once the user leaves it after changing it, so that its error shows before the form is submitted, as a category's taken slug or a staff member's taken email does. The request is a [Precognition](https://laravel.com/docs/precognition) request to the form's own `store` or `update` route, which names that field alone: the server authorizes it as it would the save, validates the field by every rule it has, `unique` included, against the values that the save would send, and stops before it writes. The browser holds a request back while the user moves quickly between fields, and sends nothing for a value that the server has already seen. A field that the user hasn't changed sends nothing, and a field's error clears as soon as the server accepts its new value.

`FormDefaults::new().live_validation()` makes every field of the panel's forms validate this way (see [Form defaults](panel.md#form-defaults)), and a field's `without_live_validation()` leaves it to the save. Live validation runs on the create and edit pages of resources, in a relation manager's form and on schema pages, while an action's modal leaves its fields to the run. The request is throttled with the other Precognition requests, at 60 a minute per user.

## Who sees and changes a field

By default, a field shows on the create, edit and View pages to everyone who opens them, and the create and edit pages let them change it. These options narrow that:

| Option | Effect |
|---|---|
| `hidden_on(Operation::Edit)`, `visible_on(Operation::View)` | Leaves the field off one of the three pages, or off every page but one. |
| `disabled()`, `disabled_on(Operation::Edit)` | Disables the field on every page, or on one. |
| `read_only()` | Shows the value, and offers no way to change it. |
| `visible_to(PostPolicy::feature)` | Shows the field to the users whom the policy method allows, and to nobody else. |
| `editable_by(PostPolicy::publish_posts)` | Shows the field to everyone, and lets only the users that the policy method allows change it; everyone else sees it read-only. |

On a page that hides it, disables it or shows it read-only, a field submits nothing, and whatever the request sends for it, the server neither validates nor writes it: an edit keeps the record's value, and a create leaves the column to its database default or to a hook. `visible_to` and `editable_by` take a `#[policy]` method that has no record, and the server calls it both as it builds the page and as it validates. A user whom `visible_to` denies gets neither the field nor its value on any page. Of a create page's URL, only the values for fields that the user sees and may change [fill](resources.md#linking-to-a-resources-pages) the form.

A post's fee shows to admins alone, a contributor sees the post's category without changing it, and the post's policy decides who publishes and who features it:

```rust
# use app::*;
use halogen::form::{Checkbox, Form, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy, Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            // An editor files a contributor's post: they see its category and list none to choose.
            Select::relationship(Post::category_id, Category::name)
                .label("Category")
                .editable_by(CategoryPolicy::view_any),
            TextInput::new(Post::fee)
                .min_value(0)
                .suffix("₫")
                .helper_text("What the magazine pays a freelance writer.")
                .visible_to(PostPolicy::view_fee),
            Toggle::new(Post::published).editable_by(PostPolicy::publish_posts),
            Checkbox::new(Post::featured).visible_to(PostPolicy::feature),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

A whole form can stop changing its record. `Form::disabled_when(condition)` takes a [condition](#conditions) over the stored record that the edit page opens, as in `form.disabled_when(field(Post::published).is_true())`: while it holds, the edit page shows every field read-only, and an update writes none of them. The create page, which has no record yet, never disables the form. A resource's [`form_locked`](resources.md#locking-the-form) does the same from the record and the user, under a warning that says why, and refuses the update with its reason, which suits a lock that the user should understand, such as The Forge's sent issues.

A `Hidden` field's value comes from the browser like any other input, so a user can change it. A value that the user may not choose, such as a post's author, belongs to `Hidden::fill_on_create`: `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes what the closure returns for the user who creates the record, whatever the input holds. No page shows or sends it, and an update leaves the column as it is, so another field of the same column, such as the read-only author select of [Relationships](#relationships), hidden on the create page, shows the value on the edit and View pages. It counts as a default for a column that the model requires. The closure takes the panel's user type, and a closure of another type is a server error when a create runs. A check that needs the user and the submitted values together belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

## Conditions

A condition reads the form's values and decides, as the user types, whether a field shows, is required or is disabled: `visible_when`, `hidden_when`, `required_when` and `disabled_when` each take one. A condition starts from `halogen::form::field` and combines with `and`, `or`, and `not` or `!`. What it can ask depends on the column's type, so a condition that the column doesn't support is a compile error, whose note names the columns that support it:

| Condition | On columns of | Holds when the field's value |
|---|---|---|
| `field(Issue::status).eq("scheduled")`, `field(Post::stage).is_in(["in_review", "ready"])` | Every type | Equals the value, or one of the values. A list matches `is_in` when any of its items does. |
| `field(Post::cover).filled()`, `field(Post::cover).blank()` | Every type | Has content, or has none. `null`, blank text, an empty list and an empty object are blank, while `false` and `0` are filled. |
| `field(Post::published).is_true()` | `bool` | Is `true`. |
| `field(Meetup::capacity).gt(100)`, `gte`, `lt`, `lte` | Numbers, `Timestamp`, `civil::Date` and `civil::DateTime`, and their `Option`s | Is above, at least, below or at most a value, or the value of another field, as in `field(Meetup::reserved_seats).gte(field(Meetup::capacity))`. |
| `field(Post::title).contains("Rust")`, `field(Meetup::stream_url).starts_with("https://")` | `String`, `Option<String>` | Contains the text, or starts with it, case-sensitively. |
| `field(Meetup::languages).count_gt(1)` | Lists | Holds more items than the count. |

The column's type also bounds what a comparison compares with. A number compares with a number of any type or with a number field, and a date with a value or a field of its own type, such as `field(Post::published_at).lt(Timestamp::now())`, so a comparison of a number with a date, or of an instant with a calendar date, doesn't compile. A field without a value compares with nothing: every comparison fails for it, and the comparison's `not` holds. A select's value compares as the text it submits, so `eq("ready")` matches the `Stage::Ready` option, while a select of numbers compares as numbers.

Conditions are evaluated twice: by the browser while the user edits the form, with no request and no code to run, and by the server as it validates. A field that a condition hides or disables is neither validated nor written, and the other conditions read it as `null`. When conditions read each other in a cycle, even through a field that a comparison reads, the panel fails to boot.

`dehydrated_when_hidden()` keeps a field's value while a condition hides it: the form submits it, the server validates and writes it as it does a shown field's, and the other conditions read it. It suits a value that a later choice only takes out of sight, which the record keeps for when the choice changes back. A field that its page hides, or that is disabled or read-only, still submits nothing.

A condition on a layout shows and hides every component it holds, as the `Group` below does with an online meetup's stream, whose address starts with `https://`. A `Callout` with a condition shows its notice only while the condition holds, as the meetup's warns once the sponsors' seats fill the whole capacity:

```rust
# use app::*;
use halogen::Status;
use halogen::form::{Callout, Form, Group, Select, TextInput, Toggle, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Meetup, MeetupPolicy, Venue};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.columns(2).components((
            TextInput::new(Meetup::title).required().max_length(255).column_span_full(),
            Toggle::new(Meetup::online).inline(false).default(false),
            // An online meetup is held at no venue.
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
                        .starts_with(["https://"])
                        .validation_attribute("stream address")
                        .required(),
                )),
            // The form writes the RTMP key and never sends it back to the browser.
            TextInput::new(Meetup::stream_key)
                .password()
                .revealable()
                .max_length(255)
                .visible_when(field(Meetup::online).is_true().and(field(Meetup::stream_url).filled())),
            TextInput::new(Meetup::capacity).min_value(1).placeholder("Unlimited"),
            // Sponsors' seats come out of the capacity, which an unlimited meetup doesn't have.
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
            // Only a paid meetup has a price.
            TextInput::new(Meetup::price)
                .min_value(10_000)
                .multiple_of(1_000)
                .step(10_000)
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

A value doesn't always come straight from the user. A field can follow other fields, or change its value on the way to the database and on the way to the page:

- `derive_from(Category::name, Derive::Slug)` fills a `TextInput` or a `Textarea` from another text field as the user types, until the user edits it: `Derive::Slug` as a URL slug, `Derive::Copy` as it is, `Derive::Lowercase` and `Derive::Uppercase` in one case, and `Derive::Trim` without the whitespace around it. `derive_from_template((Post::title, Post::excerpt), "{}: {}")` fills it from several fields, each `{}` taking the next column's value, or nothing while that field is empty, with `{{` and `}}` for braces; a template whose `{}` don't match its columns one for one fails the boot. The browser derives the value, and the server validates it as any other. A field whose value isn't the one it would derive as the page opens, such as a slug edited before, starts edited. A `ClientAction::set` beside the field derives it again on demand, such as after a rename (see [Actions beside a field](#actions-beside-a-field) and [Form actions](actions.md#form-actions)).
- `dehydrate_state(|value| ..)` rewrites the JSON value that the form sends after the field has [trimmed and stripped](#trimming-and-stripping) it and before it is validated, as The Forge lowercases a subscriber's email. `format_state(|value| ..)` rewrites the record's value before the edit and View pages show it, such as cents shown as a price. Calling either again adds a step after the ones before.
- `mutate_dehydrated_state(|email: String| ..)` changes the value once the form has validated it and before it is written, typed as its column's value, and for an [extra input](resources.md#extra-inputs), before the resource's hooks receive it. `after_state_hydrated(|name: String| ..)` changes the record's value, typed the same way, before the edit and View pages show it and before any `format_state`. A hook whose type isn't the column's fails the boot, and a stored value that doesn't read as the column's type is a server error. Calling either again adds a hook after the ones before.
- `Hidden` writes a value that no page shows: its default from the create page, and the record's own value from the edit page. It still comes from the browser, where the user can change it, so a value that isn't the user's to choose takes `Hidden::fill_on_create` (see [Who sees and changes a field](#who-sees-and-changes-a-field)).
- A change to several values at once, which reads the whole form and the record, belongs in the resource's [`mutate_before_create`, `mutate_before_save` and `mutate_before_fill`](resources.md#changing-the-forms-data) hooks.

On its way to the database, a submitted value goes through the field's stripping and trimming, its `dehydrate_state` steps, its rules, and then its `mutate_dehydrated_state` hooks. On its way to the page, a stored value goes through the field's `after_state_hydrated` hooks and then its `format_state` steps.

A tag's handle follows its name, and a subscriber's address is stored in lowercase:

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
            // The handle follows the name in lowercase until the editor writes one of their own.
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
            // Trimmed, as every text field is, and stored lowercased, so that no reader subscribes
            // twice in two cases.
            TextInput::new(Subscriber::email)
                .email()
                .required()
                .unique()
                .suffix_icon(Icon::Mail)
                .dehydrate_state(|email| match email {
                    Value::String(email) => Value::String(email.to_lowercase()),
                    other => other,
                }),
            TextInput::new(Subscriber::first_name).required().max_length(100),
            // An import writes `import`, and the website `website`.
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

A live field has the server adjust the form while the user fills it in, so that the form can complete or correct its fields from the database as the user goes. `after_state_updated` makes a field live: when the user changes it, the browser sends the form's state to the server, which runs the hook and answers with what the hook changed. The hook is an `async fn`, or an async closure such as `async |state: &mut FormState<Meetup>, user: &User| { .. }`, that takes the form's `FormState` and the panel's user and returns `laravel::Result<()>`.

When the organiser chooses a meetup's venue, The Forge fills in the capacity with the room's:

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
                .option_label(|venue: &Venue| format!("{} ({})", venue.name, venue.city))
                .after_state_updated(fill_capacity),
            TextInput::new(Meetup::capacity).min_value(1).placeholder("Unlimited"),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}

/// A meetup fills the room it's held in, and the organiser can still lower that for a smaller event.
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

A hook reads and changes the form as the browser has it, one typed column at a time, through `FormState`:

| Method | What it does |
|---|---|
| `get(Meetup::venue_id)` | Returns the field's value, typed as its field writes it, or `None` when the state holds no value that fits the column, as for a field hidden from the user. An empty `Option` column reads `Some(None)`. |
| `set(Meetup::capacity, 120)` | Sets the field's value, which the page shows as if the user had typed it. |
| `set_options(Meetup::level, [(Level::Open, "Open to all")])?` | Swaps the options that a select offers, server-loaded ones included. A save still checks the choice against the select's own options, so the swap can narrow them but never widen them. |
| `set_hidden`, `set_required`, `set_disabled` | Hides, requires or disables the field on the page, or undoes it. A field that a hook hides or disables submits nothing, and one that it requires gains its [mark](#the-required-mark). |
| `operation()` | Returns the page that the form is on: `Operation::Create` or `Operation::Edit`. |

A live field sends the state each time its value changes; that is `live()`, the default. `live_on_blur()` sends it once the user leaves the field after changing it, and `live_debounced(Duration::from_millis(500))` once the value has stopped changing for that long, which suits a text input. These options do nothing on a field without `after_state_updated`.

The state goes to `{panel}/{resource}/form-state`, a route that writes nothing and authorizes a request as the page's save would: on the create page with the policy's `create`, and on the edit page with its `update` of the record, within the resource's query scope. A user who may not save the form gets a `403`, and a record outside the scope is a `404`. The hook reads only the fields that the page shows the user, and what it sets reaches only the fields that the user may change, so a field that the user may not change isn't live for them. These requests share the throttle of [live validation](#validating-as-the-user-goes), at 60 a minute per user.

The page keeps the user's edits and the saves in order. A field that the user edits while a change is on its way keeps what they typed, and the page drops an answer that a later change or a save has overtaken. A save first sends a change that is still waiting out its debounce, and goes once the changes before it are answered, so that the form saves what the hook set; a change waits for a save the same way.

A hook changes what the page shows, while the save still validates by the fields' own rules and conditions, which the server evaluates again. A field that a save must leave out or require therefore takes `visible_when`, `disabled_when` or `required_when`, and the hook sets the values that those conditions read. A [condition](#conditions) shows or hides a field without a request, which a hook can't. Only a resource's create and edit forms send their state, so a live field in an action's modal, a schema page, the dashboard's filters, a relation manager's form, or a repeater's or a builder's item fails the boot. A test changes a live field as the browser does and asserts on what its hook set (see [Live fields](testing.md#live-fields) in the testing guide).
