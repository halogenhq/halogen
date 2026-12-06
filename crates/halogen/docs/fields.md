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
- [Sliders and code](#sliders-and-code)
- [Lists and blocks](#lists-and-blocks)
- [Layouts](#layouts)
- [Validation](#validation)
- [Who sees and changes a field](#who-sees-and-changes-a-field)
- [Conditions](#conditions)
- [Derived and transformed values](#derived-and-transformed-values)
- [Live fields](#live-fields)

## Introduction

Fields are the inputs of Halogen's forms. A resource lists them in its `form` function, which builds its create and edit pages, and its View page shows those fields read-only unless the resource has an [infolist](entries.md) of its own. Three more forms take the same fields: an [action's modal](actions.md#modals-and-input), a [schema page](panel.md#schema-pages) and the [dashboard's filters](panel.md#dashboard-filters). There, a field binds to a typed key of a struct that derives `halogen::Input` instead of a model's column. A resource's form can hold such keys as well, as its [extra inputs](resources.md#extra-inputs): values that no column stores, such as the second copy of a password. Beside its fields, a form can place [form actions](actions.md#form-actions), which work on its values before any save, [entries](entries.md#entries-in-forms), which show a value and write nothing, and [content](#content-among-the-fields) such as a line of text, an image or an empty state.

A field names its column by a typed value, as `Post::title`, and never by a string. It compiles only on the column types it can edit: `Toggle::new(Post::title)` fails to compile, with a note that lists the fields that take a `bool`.

What a form writes is the server's decision. Each field adds its rules to the server's validation, and the page shows each error under its field, in the server's words. The field decodes its input as its column's type, so a value of another type is an error on the field rather than a write. The resource writes the value through the model's setter, so the model's hooks and events run. A column of your own type works with the fields that write any column, such as `Select` and `Hidden`, once the type implements `halogen::form::FormValue`, which decodes it from its JSON input.

A create must give every column that the model requires a value: each column that is neither an `Option` nor `#[default]`, the key, or a timestamp. The panel checks this as it boots. Each such column needs a field that is required on create, has a default, or is [filled on create](#values-that-no-page-shows).

The sections below go from what a field edits, from a line of text up to a list of blocks, to the layouts that arrange fields, and then to what every field can do: validate its value, show itself to some users and not others, follow conditions, transform its value on the way in and out, and let the server adjust the form while the user fills it in.

## Available fields

| Field | Binds to | Options of its own |
|---|---|---|
| `TextInput` | `String`, an integer, a float, a `Decimal`, an IP address or a `PasswordHash`, or an `Option` of any of them but `PasswordHash` | `email`, `password`, `revealable`, `current_password`, `tel`, `url`, `numeric`, `integer`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`, `prefix_action`, `suffix_action`, `copyable`, `autocomplete`, `mask`, `default`, `default_with`, `trim`, `without_trim`, `strip_characters`; on text, `datalist` and `autocapitalize`; on a number or a `Decimal`, `min_value`, `max_value`, `step`, `multiple_of`, `gt`, `gte`, `lt`, `lte`; the [text rules](#validation) |
| `Textarea` | `String`, `Option<String>` | `rows`, `cols`, `autosize`, `disable_grammarly`, `default`, `default_with`, `trim`, `without_trim`, `strip_characters`, the text rules |
| `Select` | Any column that a form writes: text, a number, `bool`, an enum, or a list such as `Json<Vec<String>>` | `options`, `option_groups`, `enum_options`, `descriptions`, `icons`, `disable_option_when`, `options_from`, `default`, `default_with`, `searchable`, `search_debounce`, `loading_message`, `searching_message`, `no_search_results_message`, `no_options_message`, `search_prompt`, `without_selectable_placeholder`, `position`, `without_option_label_wrapping`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`; on a list, `multiple`, `reorderable`, `min_items`, `max_items`, `max_items_for_processing`; on a `bool`, `boolean` |
| `Select::relationship(Post::user_id, User::name)` | A foreign key, of the related model's key type | `searchable`, `preload`, `modify_query`, `searchable_columns`, `option_label`, `option_description`, `option_image`, `options_limit`, `ignore_record`, `create_option_form`, `edit_option_form`, and the search, messages and look of `Select` |
| `Select::belongs_to_many(Post::tags, Tag::name)` | No column: a `#[belongs_to_many]` relation | Those of `Select::relationship`, and `min_items`, `max_items`, `max_items_for_processing` |
| `Select::tree(Category::parent_id, Category::name, Category::parent_id)` | A foreign key to a model whose records nest under each other, of its key type | `expanded`, `modify_query`, `ignore_record` |
| `CheckboxList` | A list | `options`, `enum_options`, `descriptions`, `disable_option_when`, `default`, `default_with`, `columns`, `grid_direction`, `searchable`, `bulk_toggleable`, `min_items`, `max_items`, `max_items_for_processing` |
| `CheckboxList::belongs_to_many(User::categories, Category::name)` | No column: a `#[belongs_to_many]` relation | `columns`, `grid_direction`, `searchable`, `bulk_toggleable`, `min_items`, `max_items`, `max_items_for_processing` |
| `Radio` | Any column that a form writes, but a list | `options`, `enum_options`, `descriptions`, `disable_option_when`, `inline`, `columns`, `grid_direction`, `default`, `default_with`; on a `bool`, `boolean` |
| `ToggleButtons` | Any column that a form writes | `options`, `colors`, `icons`, `tooltips`, `hidden_button_labels`, `disable_option_when`, `grouped`, `columns`, `grid_direction`, `size`, `full_width`, `default`, `default_with`; on a list, `multiple`; on a `bool`, `boolean` |
| `Toggle` | `bool` | `on_icon`, `off_icon`, `on_color`, `off_color`, `inline`, `accepted`, `declined`, `default`, `default_with` |
| `Checkbox` | `bool` | `accepted`, `declined`, `default`, `default_with` |
| `DateTimePicker` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | `without_time`, `without_seconds`, `seconds`, `timezone`, `native`, `min_date`, `max_date`, `after_date`, `before_date`, `after`, `after_or_equal`, `before`, `before_or_equal`, `disabled_dates`, `first_day_of_week`, `default_focused_date`, `close_on_date_selection`, `hours_step`, `minutes_step`, `seconds_step`, `prefix_icon`, `suffix_icon`, `default`, `default_with` |
| `DatePicker` | Those of `DateTimePicker`, which it is without the time | Those of `DateTimePicker` |
| `DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)` | Two columns of one kind of date, each a column that `DateTimePicker` takes | `without_time`, `without_seconds`, `seconds`, `timezone`, `min_date`, `max_date`, `after_date`, `disabled_dates`, `first_day_of_week`, `default_focused_date`, `hours_step`, `minutes_step`, `seconds_step` |
| `TimePicker` | `civil::Time`, `Option<civil::Time>` | `without_seconds`, `seconds`, `native`, `min_time`, `max_time`, `minutes_step`, `default`, `default_with` |
| `ColorPicker` | `String`, `Option<String>` | `format`, `alpha`, `swatches`, `default`, `default_with` |
| `Slider` | An integer, a float or a `Decimal`, a `Json<[T; 2]>` pair of one, or an `Option` of either | `min_value`, `max_value`, `step` |
| `Hidden` | Any column that a form writes | `default`, `default_with` |
| `Hidden::fill_on_create(Post::user_id, \|user: &User\| user.id)` | Any column that a form writes | None: no page shows or sends it |
| `FileUpload` | A path, a `String`, or a list of them, or an `Option` of one | `disk`, `directory`, `visibility`, `image`, `accepted_file_types`, `max_size_kb`; on a list, `reorderable` |
| `RichEditor` | HTML in a `String`, or TipTap JSON in a `Json<Value>`, or an `Option` of one | `toolbar_buttons`, `disable_toolbar_buttons`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_visibility`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` |
| `MarkdownEditor` | `String`, `Option<String>` | `toolbar_buttons`, `disable_toolbar_buttons`, `default`, `default_with`, the text rules |
| `CodeEditor` | `String`, `Json<Value>`, or an `Option` of one | `language`, `default` |
| `TagsInput` | A list of text, or with `TagsInput::separated(column, ",")` a `String` | `suggestions`, `tag_prefix`, `tag_suffix`, `split_keys`, `color`, `min_items`, `max_items`, `tag_rules`, `max_items_for_processing`, `trim`, `without_trim`, `strip_characters` |
| `KeyValue` | `Json<BTreeMap<String, String>>`, or an `Option` of one | `key_label`, `value_label`, `key_placeholder`, `value_placeholder`, `without_adding`, `without_deleting`, `without_editing_keys`, `without_editing_values` |
| `Repeater` | A `Json<Vec<T>>` of a struct that derives `halogen::Input`, or an `Option` of one | `schema`, `item_label`, `add_action_label`, `min_items`, `max_items`, `cloneable`, `collapsible`, `collapsed`, `without_reordering`, `without_adding`, `without_deleting`, `max_items_for_processing`, `without_max_items_for_processing` |
| `Repeater::has_many(Meetup::agenda_items)` | No column: a `#[has_many]` relation | Those of `Repeater`, and `order_column` |
| `Builder` | A `Json<Vec<E>>` of an enum that derives `halogen::Blocks`, or an `Option` of one | `block`, and the options of `Repeater` but `schema` and `item_label` |

Each field also binds to a resource's [extra input](resources.md#extra-inputs), exactly as it binds to a column of the input's Rust type: `TextInput::new(StaffInput::password_confirmation)` takes a `String`. The form validates the extra input and hands its value to the resource's hooks, and it never writes it to the record.

A [custom field](plugins.md#custom-fields-columns-and-entries) covers what no built-in field does, with a control of your own. A Rust type names the control and types its props, and your asset module draws it: as a component of the panel's [renderer](renderers.md), a React component with `halogen-react`, or as a framework-free custom element, which every renderer hosts. The panel puts the label, the required mark, the helper text and the error around the control either way, and the server validates the field, evaluates its conditions and writes its value exactly as it does for a built-in field.

## Options of every field

These options set a field's label, its explanations and its place in the form, whatever the field edits:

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

Options that show an icon, such as `hint_icon`, `prefix_icon` and `on_icon`, take a `halogen::Icon`: one of lucide's, as `Icon::Globe`, or one that the application's asset module registers, as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)). Options that show a color take a `halogen::Color`, such as `Color::Info`.

Other options apply to every field too, and each has its own section: the [default](#defaults), the [rules](#validation) that concern neither text, numbers nor dates, [validating as the user goes](#validating-as-the-user-goes), [who sees and changes](#who-sees-and-changes-a-field) the field, its [conditions](#conditions), the [transforms](#derived-and-transformed-values) of its value, and its [live hook](#live-fields).

### The required mark

A field that the page requires ends its label with a mark: an asterisk that screen readers skip, then the word "required", which only screen readers read. The mark tracks what the page requires. A `required()` field has it on every page, a `required_on(Operation::Create)` field on the create page alone, and a field that a [condition](#conditions) or a [live hook](#live-fields) requires gains the mark and loses it again as the user fills the form in.

The input itself carries `required`, so assistive technology announces it, while the check stays with the server rather than the browser. A field whose label is hidden shows no mark, and `without_required_mark()` drops it from a field whose requirement goes without saying.

### Hints, helper text and slots

`helper_text` and `hint` take plain words or a `halogen::form::Text`. `Text::markdown("Starts with `https://`")` turns Markdown, with its links, emphasis, code and lists, into HTML on the server, and sanitizes that HTML with the [rich editor's](#files-and-rich-content) allow-list before any page receives it, so the browser never renders a `<script>` or a `javascript:` link from it. A single paragraph shows as a line of text. `hint_color` colors the hint's text and icon, and `hint_icon_tooltip` gives the icon a tooltip that a keyboard reaches as well as a pointer. Screen readers hear both the helper text and the hint as the input's description.

Slots, built with `halogen::form::Slot`, add more around the field. `after_label` puts one after the label, ahead of the hint, and `below_content` one under the input, after the helper text. Each call adds one slot:

- `Slot::text(..)` shows words or Markdown, and `Slot::icon(..)` an icon. Both take `with_icon` and `color`.
- `Slot::character_count()` counts the value's characters as the user types, out of the field's `max_length` when it has one, as "42 / 500", and turns red past it. It belongs under the input, so `after_label(Slot::character_count())` panics as the panel builds the form.

A post's canonical URL says in Markdown, in the information color, that only the import sets it, with a tooltip on the icon that tells why, and its excerpt counts toward its 500 characters:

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

[Form actions](actions.md#form-actions) can sit beside a field and work on the form's values as they stand, before any save. Their place sets how they look, and their kind sets where they run:

- At the end of the label's row, `hint_action::<A>()` places a server action, as The Forge's Settings page does with the test email beside its contact address, and `hint_client_action` places an action that the browser runs alone, such as "Generate from name" beside a slug, or a copy to the clipboard.
- Inside a `TextInput`'s box, before or after the input, `prefix_action` and `suffix_action` place server actions, and `prefix_client_action` and `suffix_client_action` browser ones.

An action shows while its field shows. A category's slug takes its name's slug again on request, and an admin regenerates a staff member's API token and copies it:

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

A field that only copies its own value needs no action: a `TextInput`'s [`copyable()`](#masks-suggestions-and-copying) adds the copy button by itself.

### The panel's form defaults

The panel gives every field of its forms three defaults, which `Panel::form_defaults(FormDefaults::new()..)` changes and a field's own option overrides (see [Form defaults](panel.md#form-defaults)):

| Unless the panel changes it | Panel-wide change | A field's own choice |
|---|---|---|
| A text field [trims](#trimming-and-stripping) its value | `FormDefaults::new().without_trim()` | `trim()`, `without_trim()` |
| A date and time picker shows the [seconds](#dates-and-times) | `FormDefaults::new().without_seconds()` | `seconds()`, `without_seconds()` |
| A field waits for the save to be validated | `FormDefaults::new().live_validation()` | `live_validation()`, `without_live_validation()` ([Validating as the user goes](#validating-as-the-user-goes)) |

The Forge's panel sets every picker to the minute with `FormDefaults::new().without_seconds()`, and keeps the other two defaults.

## Defaults

A field that the [table of fields](#available-fields) lists with `default` opens the create page holding a value, unless the page's URL [fills the field](resources.md#linking-to-a-resources-pages). When a create's input leaves such a field out, the create writes the default. The user is free to change it.

- `default(value)` gives everyone the same value, as every post starts as a draft.
- `default_with(|user: &User| ..)` computes the value as the create page opens, from the user who opens it and from whatever else the moment knows, such as the time. The closure takes the panel's user type and returns any value that the column takes, so `None` leaves an `Option` column empty.

A field's [`after_state_hydrated`](#on-the-way-to-the-database-and-back) hooks run on the default as the create page opens, as they run on a stored value as the edit page opens. A value that isn't the user's to choose, such as a post's author, doesn't belong in a default: [`Hidden::fill_on_create`](#values-that-no-page-shows) writes it, and no page shows it.

The Forge's newsletter goes out on Monday mornings, so an issue starts scheduled for 08:00 on the coming Monday, in the newsletter's time zone:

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

A `default` or a `default_with` whose value the column doesn't take is a server error as the create page opens, and so is a `default_with` closure that takes another user type than the panel's.

## Text

`TextInput` edits one line of text. `email()`, `tel()` and `url()` give it an input of that kind, and the server checks the format. `password()` masks what the user types. On a text column, `numeric()` and `integer()` ask for a number that the column stores as text.

On a number column, the field is a number input, and any Rust integer type, from `i8` to `u64` and `usize`, asks for a whole number. The bounds are written in the column's own number type: `min_value(1)` on an `i32` column, `min_value(0.5)` on an `f64` one. `multiple_of` has the server check a step, whereas `step` only sets the browser's arrows, and `gt`, `gte`, `lt` and `lte` compare the number with another number field's. JavaScript holds an integer exactly only up to 2<sup>53</sup>, so a larger one, such as a big `u64` key, travels to the browser as text, and every field and filter reads it back in either form.

Some column types shape the input without an option:

- A `laravel::numeric::Decimal` column, such as a price, asks for text that reads as a number and sends its digits as the user typed them, so that no float rounds them on the way. The value travels as text, such as `"19.99"`, its bounds and step are written as `f64`, as in `min_value(0.01)`, and a table column shows it in a currency with [`money("EUR")`](columns.md#text-columns).
- An `IpAddr` column requires an IP address of either version, and an `Ipv4Addr` or `Ipv6Addr` column one of its own version.
- A `PasswordHash` column always takes a password input. The column's setter hashes the plaintext, and the input never shows what the record holds. The edit page writes no blank password, so a user who leaves the input empty keeps the current one. `revealable()` adds a button that shows what was typed.

`Textarea` edits several lines. `rows(3)` sets how many show and `cols(60)` how many characters wide the box is, and `autosize()` grows the box with its text, so that it never scrolls. `disable_grammarly()` keeps the Grammarly browser extension out of the box, for text that it would mangle, such as code or a template. `TextInput`, `Textarea` and `MarkdownEditor` take the text rules of [Validation](#validation).

A venue's form uses most of the text options, and a post's excerpt grows as the writer types and counts its characters:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Autocapitalize, Autocomplete, Form, Select, Slot, TextInput, Textarea};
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
            // The cities that already host meetups come first; any other is typed as it is.
            TextInput::new(Venue::city)
                .required()
                .max_length(100)
                .datalist(["Hà Nội", "Hồ Chí Minh City", "Đà Nẵng", "Singapore", "Bangkok"])
                .autocapitalize(Autocapitalize::Words)
                .autocomplete(Autocomplete::AddressLevel2),
            // The Forge holds its meetups in three countries.
            TextInput::new(Venue::country_code)
                .label("Country")
                .required()
                .alpha()
                .length(2)
                .one_of(["VN", "SG", "TH"])
                .helper_text("VN, SG or TH."),
            // Organisers paste the number into their phones on the night.
            TextInput::new(Venue::phone).tel().max_length(30).copyable(),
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

A text `prefix` or `suffix`, such as `/categories/` before a slug or `₫` after a price, sits on a muted add-on of its own, apart from what the user types, while a `prefix_icon` or a `suffix_icon` sits inside the box.

### Masks, suggestions and copying

A mask shapes the text as the user types it, and the server still checks what arrives:

- `mask(Money { thousands: ',', decimal: '.', precision: 0 })`, on a number column, groups the number's thousands once the input loses focus, as `1,250,000`, with `precision` digits after its decimal separator, and opens a phone's number keyboard. The input still writes the JSON number that the text reads, so the column's rules check a number, and text such as `"1,250,000"` sent as it is fails as any text in a number field does.
- `mask(Pattern::new("ISSN 9999-9999"))`, on a text column, types the pattern's fixed characters for the user and drops a character that its place doesn't take: `9` takes a digit, `a` a letter and `*` either. The server requires the whole text to match the pattern.

A mask of the wrong kind doesn't compile: `Money` takes a number column and `Pattern` a text one.

Three options help the user fill a text input in. `datalist([..])` offers suggestions as the user types, which the browser draws, and the user may type anything else. `autocapitalize(Autocapitalize::Words)` tells a phone's keyboard what to capitalize, such as the first letter of each word of a city, or `Autocapitalize::None` for a code or a handle. `autocomplete(Autocomplete::AddressLevel2)` names what the browser may fill in from what it knows, with the tokens of the HTML standard as a typed enum, from `Autocomplete::Name` to `Autocomplete::Url`. A password input fills `new-password` unless it says otherwise. `datalist` and `autocapitalize` compile only on a text column.

`copyable()` adds a button after the input that copies its value, and says in a toast that it did, as The Forge's venue phone does. A password input has no copy button, so `copyable` doesn't compile after `password()`.

On a password input, `current_password()` asks for the user's current password, as a profile page does before a change of email address. It fills `current-password`, and when the user types something, the server checks it against the user's password, with the same budget of five guesses a minute that the panel's [password update](panel.md#authentication-pages) uses. A wrong password is an error on the field, and an empty one passes, so a page that needs the password in some cases adds the `required` rule for them, as The Forge's profile page does once the email changes. `current_password` compiles only after `password()`.

Each of these options compiles only where it means something: `revealable` and `current_password` after `password()`, `copyable` without it, and the number options on a number or a `Decimal` column.

### Trimming and stripping

Pasted text often brings stray spaces with it. `TextInput`, `Textarea` and `TagsInput` therefore trim the whitespace at the start and end of their text, and of each tag, on the server, before the form validates it. The spaces around a pasted headline or address never reach the database, and a title made only of spaces is no title at all, so `required` fails on it. On an `Option` column, text that trimming leaves empty is stored as `None`, as an empty input is. The Forge trims its post titles and its subscribers' addresses this way, with no option.

- `without_trim()` keeps one field's whitespace, for text where it means something, and `trim()` trims one field in a panel whose [form defaults](#the-panels-form-defaults) turn trimming off. A password is never trimmed, because its spaces are part of it.
- `strip_characters([",", " "])` removes each listed character wherever it appears in the text, before the trim, as for a number that the user types with separators. Each call adds to the characters that the earlier calls listed.

Both happen first on the value's [way to the database](#derived-and-transformed-values), before the field's `dehydrate_state` and its rules, so the rules check the cleaned text.

### Colors

A `ColorPicker` edits a color that a text column stores as CSS text. Its input holds the text, beside a swatch that opens a picker with an area, a hue slider and the field's swatches. An empty input shows a crossed swatch, and on a nullable column, a button beside the input clears the color.

- `format(ColorFormat::Oklch)` writes the color in another notation than hex, as `oklch(0.7686 0.1647 70.08)`, and the picker edits that space's channels. `ColorFormat::Rgb` and `ColorFormat::Hsl` write the other two. The server requires a color in the field's notation, so a hex field refuses `orange`.
- `alpha()` adds a slider that makes the color transparent, which the text then says.
- `swatches([..])` offers a palette to pick from at once, such as the brand's colors.

The website's theme gives each section of The Forge one of a few accents:

```rust
# use app::*;
use halogen::form::{ColorPicker, Form, TextInput};
use halogen::table::{ColorColumn, Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, record_title_attribute = Category::name)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            ColorPicker::new(Category::color)
                .swatches(["#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#0d9488", "#ea580c", "#db2777"])
                .helper_text("The section's accent on the website."),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            ColorColumn::new(Category::color).label("Accent"),
        ))
    }
}
# fn main() {}
```

## Choices

`Select`, `Radio`, `CheckboxList` and `ToggleButtons` choose among options. The server refuses any value outside a field's options. An option whose value the column's type can't hold panics as the panel builds the form, so a mistyped option stops the boot.

On an enum column, `enum_options()` offers the variants, once the enum derives `halogen::HasLabel` and `halogen::HasOptions`. A variant's label is its `#[label("..")]`, as The Forge's `Amenity::Wifi` reads "Wi-Fi", or otherwise its name in sentence case, and the field writes the variant's serde name. Three more derives give each variant what a choice can show:

- `halogen::HasColor`, a `halogen::Color` from `#[color(..)]`;
- `halogen::HasIcon`, a `halogen::Icon` from `#[icon(..)]`;
- `halogen::HasDescription`, a description from `#[description("..")]`.

Who may read a post is one of three choices:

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

`Visibility::options()` lists the variants with their labels, for `ToggleButtons::options`, a table column's `labels` or a filter's `options`. `Visibility::colors()`, `Visibility::icons()` and `Visibility::descriptions()` list the rest in the variants' order: colors and icons for toggle buttons, badges and icon columns, descriptions for a radio, a checkbox list or a select. `HasColor` and `HasIcon` need a color and an icon on every variant, whereas `HasDescription` leaves a variant without `#[description]` undescribed. With these lists, a value looks the same on its form's buttons, in the list and on its View page, as a post's stage does. A builder takes the lists rather than reading the enum's traits, because Rust has no specialization that could tell an enum that derives them from one that doesn't.

The choice fields share a few options:

- On a `bool` column, `boolean()` offers "Yes" and "No".
- `disable_option_when(|value| ..)` shows the options for which the closure holds, by the text that each submits, without letting the user choose them, and the server refuses them in a write. `Select` takes `option_groups` too, which files its options under headings.
- On a list column, `multiple()` takes several options, between `min_items` and `max_items` of them. A `CheckboxList` takes `min_items` and `max_items` as well, and once it holds its most, the other boxes can't be checked.
- A write that sends a multiple select, a checkbox list or a tags input more than 500 values is a `422` on the field before a single value is read. `max_items_for_processing` moves that cap, and `without_max_items_for_processing()` lifts it.

Each field then shows its options in its own way:

- A `Select` lists them in a dropdown, which `searchable()` narrows as the user types. `descriptions([(value, "..")])` puts a line of text under an option's label and `icons([(value, Icon::..)])` an icon before it, most often from an enum's `descriptions()` and `icons()`. A pair whose value isn't one of the select's options panics as the panel builds the form, with the select's name. On a list column, `reorderable()` lets the user put the chosen options in order, with a button that moves each one up and one that moves it down, and the field writes them in that order. `reorderable` compiles only on a list column.
- A `Radio` and a `CheckboxList` explain each option under it with `descriptions`. A radio's `inline()` lines the options up in a row. Both lay their options out in `columns(2)`, or in `Breakpoints` whose count follows the screen's width, filled row by row, or down each column in turn with `grid_direction(GridDirection::Column)`, which keeps an alphabetical list reading downwards.
- A `CheckboxList` with `searchable()` shows a search box that narrows its options to those whose label holds what the user types, and with `bulk_toggleable()` a link that checks or unchecks every option.
- `ToggleButtons` shows them as buttons with `icons` and `colors`, and `grouped()` joins the buttons into one control. `columns` and `grid_direction` lay them out as a radio's options, `full_width()` stretches them across the field, and `size(ActionSize::Large)` sizes them as an action's buttons, `ActionSize::Medium` by default. `tooltips([..])` gives each button a tooltip, and then `hidden_button_labels()` shows each button's icon alone, while its label still names it for a screen reader. Every option needs an icon and a tooltip for that, so `hidden_button_labels` compiles only after `tooltips`, and an option without either panics as the panel builds the form.
- `Toggle` switches a `bool` on and off, with `on_icon`, `off_icon`, `on_color` and `off_color`.
- `Checkbox` checks a `bool`. `accepted()` requires it checked, as terms are, and `declined()` requires it unchecked, and a `Toggle` takes both too.

The meetup form picks a kind, a level, the languages spoken in the order the meetup speaks them, and the audiences invited, and a venue's amenities show as icons that name themselves on hover:

```rust
# use app::*;
use halogen::form::{CheckboxList, Form, Select, TextInput, ToggleButtons};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasDescription, HasIcon, HasOptions};

use crate::models::{Amenity, Audience, Level, Meetup, MeetupKind, MeetupPolicy, Venue, VenuePolicy};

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
            // The first language is the one the meetup is held in.
            Select::new(Meetup::languages)
                .options(LANGUAGES)
                .multiple()
                .searchable()
                .min_items(1)
                .max_items(3)
                .reorderable()
                .default(["vi"]),
            CheckboxList::new(Meetup::audiences)
                .enum_options()
                .descriptions(Audience::descriptions())
                .columns(2)
                .bulk_toggleable(),
            Select::new(Meetup::paid).boolean().label("Paid entry").default(false),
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
            ToggleButtons::new(Venue::amenities)
                .options(Amenity::options())
                .icons(Amenity::icons())
                .tooltips(Amenity::options())
                .hidden_button_labels()
                .multiple(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name).sortable().searchable(),))
    }
}
# fn main() {}
```

### The select's search, messages and look

A select words what its list says, places the list and frames itself with these options, which a [relationship select](#relationships) takes as well:

- `search_debounce(Duration::from_millis(500))` sets how long a searchable relationship select waits after the user stops typing before it searches, in place of the renderer's own pause.
- `loading_message`, `searching_message`, `no_search_results_message`, `no_options_message` and `search_prompt` replace the panel's messages for that select: while its first options load, while a search runs, when a search finds nothing, when it has no option at all, and while the search box is empty.
- `without_selectable_placeholder()` keeps a select on a nullable column from going back to no choice once the user made one: its list offers no empty option and it shows no clear button.
- `position(SelectPosition::Top)` opens the list above the select rather than below it, where there is room. `SelectPosition` comes from `halogen::schema`.
- `without_option_label_wrapping()` cuts a long option label short on one line, rather than wrapping it.
- `prefix("..")`, `suffix("..")`, `prefix_icon(Icon::..)` and `suffix_icon(Icon::..)` put text or an icon on either side of the select, as on a text input. They aren't part of the value.

### Options that follow other fields

A select can take its options from the rest of the form. `options_from(Post::category_id, subcategories)` loads them from an async function of another field's value, as a post's subcategory follows its category, and `options_from((Booking::venue_id, Booking::floor), rooms)` from a function of a tuple of up to four fields' values, such as `|(venue, floor): (i64, i32)| async move { .. }`.

- The function runs on the server, so it may query the database.
- While a parent field has no value, the function isn't called, and the select has no options.
- A moment after a parent's value changes, the page loads the options again and drops a choice that isn't among them.
- A write may choose only among the options of the parent values that it writes.

A post's form chooses its stage, its subcategory, its readers and whether it takes comments:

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

`Select::relationship(Post::user_id, User::name)` chooses a related record for a foreign key, and labels each option with a text column of the related model. The column holds the related model's key, or an `Option` of it, so a column of any other type, such as `Post::title`, doesn't compile. In a resource's form, the panel boots only when one of the model's `#[belongs_to]` relations keeps its key in that column. An action's input has no relations, so there the select chooses a record for any column of the key's type.

The options come from the panel's resource of the related model, and without one the panel fails to boot. The select offers only the records inside that resource's `query` scope, and only to a user whom its `view_any` allows. A write that chooses any other record is an error on the field.

`Select::belongs_to_many(Post::tags, Tag::name)` and `CheckboxList::belongs_to_many(User::categories, Category::name)` choose several records of a `#[belongs_to_many]` relation, which the save syncs inside its transaction. The checkbox list shows the first 50 records by title, which its `searchable()` narrows in the browser, as an editor's beats are. A relationship's options come from the server, so `descriptions` and `disable_option_when` panic on a relationship's checkbox list as the panel builds the form. Their writes share the 500-value cap of the other list inputs, drop repeated keys, and check the added keys in a single query.

A relationship select narrows and labels its records with these options:

- It loads its first options as it opens, or, with `preload()`, as soon as it shows, which suits a magazine's handful of categories.
- As the user types, it searches the related records on the server by its title column, or by the columns of `searchable_columns`.
- A search or a preload loads 50 records, or as many as `options_limit(n)` says. A static select's options are all on the page already, so the limit concerns relationships alone.
- `modify_query` narrows both the options and what a write may choose.
- `option_label` labels each option from its whole record. `option_description(|user: &User| ..)` adds a line under the label, and `option_image(User::avatar_url)` an image before it, such as a portrait; both return an `Option<String>`.
- `ignore_record()` leaves out the record being edited, for a relationship of a model with its own records.

A read-only select shows the related record's title. A post's edit page shows its author that way, while its create page leaves the author to `Hidden::fill_on_create`. Its reviewers show with their portraits, and an editor who needs a tag that the magazine hasn't used yet adds it from the post:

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
            Select::belongs_to_many(Post::tags, Tag::name).create_option_form(),
            // Editors choose the reviewer among the verified staff, found by name or email.
            Select::relationship(Post::reviewer_id, User::name)
                .label("Reviewer")
                .editable_by(PostPolicy::assign_reviewer)
                .modify_query(|query, _user: &User| query.filter(User::email_verified_at.is_not_null()))
                .searchable_columns([User::name, User::email])
                .option_label(|reviewer: &User| format!("{} ({})", reviewer.name, reviewer.email))
                .option_image(User::avatar_url)
                .visible_when(field(Post::stage).is_in(["in_review", "ready"])),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

### Creating and editing the related record in place

A relationship select can open the related resource's own form in a modal, so that the user adds a record that doesn't exist yet, or fixes the chosen one, without leaving the page. `create_option_form()` shows a button beside the select that opens the related resource's create form, and `edit_option_form()` one that opens the edit form of the chosen record. The Forge's meetup form does both for its venue, `Select::relationship(Meetup::venue_id, Venue::name).create_option_form().edit_option_form()`, so a moderator books a new venue, or corrects one's address, while scheduling a meetup.

- **The form is the related resource's.** The modal holds that resource's form as the user may see it, with its fields, rules and hooks. Its save runs that resource's write path, so its policy, validation, unique rules and [write events](resources.md#transactions-and-write-events) all apply.
- **The saved record is chosen.** It comes back as an option, labelled as the select labels its options, and the select chooses it: a multiple select adds it, and a single select takes it in place of its value, or relabels the record it already holds.
- **The related policy decides.** The buttons show only to a user whom the related resource's policy allows: `view_any` and `create` for the create form, `view_any` for the edit form, whose load and save also check `update` on the chosen record. A user without the grant sees no button, and a direct request gets a `403`.
- **The edit form shows what the user may see.** It opens on the record whose key the select holds, inside the related resource's query scope, and carries none of the values of the fields that the user may not see, such as a venue's door code for an editor who books venues but doesn't open them. It brings the labels of the record's own relationship choices and the previews of its files, and its file fields upload for the related resource and its record, as that resource's edit page does.

The modal's routes are `GET` and `POST {panel}/{resource}/fields/{field}/option-form`, and `GET` and `PATCH {panel}/{resource}/fields/{field}/option-form/{key}`, where `key` is the chosen record's key as the select holds it, which the server looks up by the related resource's route key. A save goes back with its errors under their own error bag, so they never land on the page's fields, or with the saved option flashed as `option`. In tests, `halogen::testing`'s `option_form`, `create_option`, `edit_option_form` and `update_option` send the modal's four requests as the browser does.

### Trees

`Select::tree(key, title, parent)` chooses a record of a model whose records nest, such as a category under its parent, and shows them as a tree that the user expands:

- `key` is the foreign key that the field writes, `title` the related model's column that labels each record, and `parent` the related model's column that holds the key of the record each one sits under. `parent` must hold a key of the related model, or the field fails to compile.
- The tree loads every record that the related resource lets the user see, up to a thousand, ordered by title under each parent. Only the branches above the chosen record start expanded, and `expanded()` opens them all.
- `modify_query(|query, user| ..)` narrows the records, as on a relationship select, and a nullable column gets a clear button.
- `ignore_record()` leaves the record being edited, and every record under it, out of a tree over the form's own model, so a category can't sit under itself.

The browser leaves those records out, and the server refuses a write that chooses one, however it was sent. The save walks up from the chosen parent through the parents of the related model's records, and a walk that reaches the record being edited is an error on the field. It locks each record it reads until its transaction ends, and a resource with a tree always runs its updates in a transaction, so two saves that each move a category under the other can't close a loop between them.

The Forge's sections nest under each other:

```rust
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, record_title_attribute = Category::name)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            // A section sits under any other but itself and those under it.
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name).sortable().searchable(),))
    }
}
# fn main() {}
```

## Dates and times

An instant, a `Timestamp` column, is read and shown by `DateTimePicker` in the [panel's time zone](panel.md#time-zones), whose offset the picker shows beside its input, with the zone's name in its tooltip, and stored in UTC. `timezone("Asia/Ho_Chi_Minh")` gives one picker a zone of its own, by its IANA name. A name that the zone database doesn't know panics as the panel builds the form.

A day and a wall time belong to no zone:

- A `civil::DateTime` column takes a wall time from the picker, a date and a time of day that no zone moves, and a `civil::Date` column takes a day.
- `DatePicker` picks a day as well: it is `DateTimePicker` with `without_time()`. A day picked for a `Timestamp` column is stored as its midnight UTC, so that it reads the same in every zone, and a day picked for a `civil::DateTime` column as its midnight.
- `timezone` on a `civil::Date` or `civil::DateTime` column panics as the panel builds the form.
- For a `civil::Time` column, `TimePicker` picks a time of day.

A picker is an input for the date, with a button at its end that opens a calendar, and beside it, unless it picks a day alone, an input for the time. The date input reads a date typed in the user's language, such as `3/4/2027` in American English, or as an ISO date, once the user presses Enter or leaves it. The time input takes each of its parts in turn, on the clock of the user's locale, and the arrow keys step the part that has the focus. A date picked without a time takes midnight until a time is picked. Below the `sm` breakpoint, the time and the zone's offset go under the date. `native()` shows the browser's own input instead, which the browser draws and words in its own way: it takes the bounds, but neither the calendar's options nor the list of steps below, which the server still checks.

The calendar takes these options:

- `first_day_of_week(Weekday::Monday)` starts its weeks on that day, rather than on the day that the user's locale starts them.
- `disabled_dates([civil::date(2026, 12, 25)])` strikes dates out of the calendar, and the server rejects them. An instant's date is read in the picker's zone. Each call adds dates.
- `default_focused_date(date)` opens an empty picker's calendar on that date rather than on today, such as the day of the event that most entries belong to.
- `close_on_date_selection(false)` keeps the calendar open after a pick. It closes by default, since the time has an input of its own.

`hours_step(2)`, `minutes_step(15)` and `seconds_step(30)` let a time's hour, minute or second be a multiple of the step only, counted in the picker's zone, and the server rejects any other time with a message such as "The starts at field's minutes must be a multiple of 15." With an hours or a minutes step, the time input becomes a list of the times that the steps allow, in whole minutes, which also shows a stored time off the steps until the user changes it. A seconds step keeps the time's parts and shows the seconds. An hours step from 1 to 23, and a minutes or a seconds step from 1 to 59, is all a picker takes; any other panics as the panel builds the form. `TimePicker` takes `minutes_step` as well, and lists its times between `min_time` and `max_time`.

The pickers take these bounds, which the server enforces as it validates:

- `min_date` and `max_date` bound the days the picker offers, and hold a save to the same days: an instant's day in the picker's zone, a wall time's day as it stands, and for a picker without the time, the day it picked.
- `after_date(Date::Now)` and `before_date(Date::Now)` require a moment after or before the one at which the server validates, and `Date::Today` a day after or before today in the picker's zone, which suits a moment to come, such as a newsletter's send time. The server reads the time from Laravel for Rust's clock, so a test that travels in time moves it too.
- `after`, `after_or_equal`, `before` and `before_or_equal` compare the value with another date field's.
- `TimePicker`'s `min_time` and `max_time` bound the time of day.

`DateTimePicker` and `TimePicker` show the seconds unless the panel's [form defaults](#the-panels-form-defaults) leave them out. `without_seconds()` drops them from one picker, and `seconds()` shows them on one picker of a panel that drops them. A picker without seconds writes a time without any. The Forge's panel sets every picker to the minute with `FormDefaults::new().without_seconds()`, since its posts, meetups, agenda slots and issues are scheduled to the minute.

### Ranges

`DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)` picks a range from a start to an end in one calendar: the first pick sets the first day, and the second the last. Each end has an input of its own, labelled by its column, with a time beside it unless the range picks dates only, and the range's own label names the two together. It writes each column as a `DateTimePicker` writes its own, and requires the end on or after the start. The range is whole or empty: it writes both ends or, on two nullable columns, neither, and clearing either date clears both. A start that the model requires makes the range required. Both columns hold the same kind of date, two instants, two wall times or two days, or the panel fails to boot.

The range's options apply to both ends, as `timezone`, the calendar's options, the steps, `min_date`, `max_date` and `after_date` do. Like a field, it takes a label, helper text, a place in the grid, `hidden_on` and conditions.

Every Forge meetup takes place on Hanoi time, so its pickers keep to Hanoi's zone even for an organiser working from elsewhere, and its venues book their rooms by the quarter hour. No post is published before the day the magazine was founded:

```rust
# use app::*;
use halogen::form::{DatePicker, DateRangePicker, DateTimePicker, Form, Group, TextInput};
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
            // Venues book their rooms by the quarter hour.
            DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
                .label("When")
                .timezone(TIMEZONE)
                .minutes_step(15)
                .column_span_full(),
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

A `FileUpload` sends each file as soon as the user picks it, to `{panel}/uploads`. That request validates the file by the field's `image`, `accepted_file_types` and `max_size_kb`, keeps it for a day on the panel's [files disk](panel.md#requests-and-writes), and answers with a token bound to the session, which the form submits in the file's place. Inside its transaction, the save copies each upload to the field's disk and directory. Once the transaction commits, it deletes the upload and every file that the save took off the record. A save accepts only those tokens, `null`, and the paths that the record already holds, so another record's path or a forged token is a `422`.

The edit and View pages preview the files, through signed URLs that last 30 minutes for a private disk. The disk named `public` is public and every other disk private, unless `visibility(FileVisibility::Public)` or `FileVisibility::Private` says otherwise. On a list column, a `FileUpload` takes several files, and `reorderable()` lets the user put them in order, as with a venue's photos, whose first one leads on the website.

A `RichEditor` is a TipTap editor. It writes HTML to a text column, or TipTap's JSON document to a `Json<Value>` column.

- **Sanitizing.** The server sanitizes every save against the elements, attributes and URL schemes that the editor writes, whatever the browser sends, so a `<script>`, an `onerror` attribute or a `javascript:` link never reaches the database. The Markdown of a field's [hint, helper text and slots](#hints-helper-text-and-slots) goes through the same allow-list.
- **Images.** The editor's images upload as a `FileUpload`'s files do: images of up to 12 MB, on the default disk, unless the `file_attachments_*` options say otherwise. The content keeps each image's path in `data-id`. A save refuses an ID that is neither an upload of the field nor an image that the record already holds, and deletes the images it removed from the content.

A `MarkdownEditor` stores the Markdown as written, raw HTML included. Its preview renders it with marked and sanitizes the HTML with DOMPurify. Sanitize it as well wherever your application renders it.

`toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])` lays an editor's toolbar out as groups of buttons, and `disable_toolbar_buttons` takes buttons off the default toolbar. A `MarkdownEditor` takes `MarkdownEditorTool`s.

A post's body images and its licensed cover stay private, while a meetup's blurb and slides go on the website:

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

## Sliders and code

A `Slider` picks a number by moving a thumb along a track, from `min_value` to `max_value`, which are 0 and 100 unless they say otherwise. It binds to a number column, an integer, a float or a `Decimal`, or an `Option` of one, and its bounds are written in the column's own number type, as a `TextInput`'s are: `Slider::new(column).max_value(50).step(5)`. The server rejects a value outside the bounds, while `step` only sets how far each move takes the thumb, from the lowest value up. The value shows beside the label, and the thumb moves by a step with the arrow keys, by ten steps with Page Up and Page Down, and to the bounds with Home and End.

On a `Json<[T; 2]>` column of a number type, the slider picks a range, with a thumb for its low end and one for its high end, which screen readers hear as the low and the high end of the field, and it writes the pair as a JSON array. The server rejects a pair with an end outside the bounds, and one whose low end is above its high end. A nullable column's empty value shows the thumbs at the bounds until one moves.

A `CodeEditor` edits code on CodeMirror, in a monospaced editor that numbers its lines. The page loads it in a chunk of its own, the first time a form shows one. It binds to a `String` column, which it writes the code into as written, or to a `Json<Value>` column, or an `Option` of either. `language(Language::Json)` highlights JSON and has the server reject text that isn't JSON. On a `Json<Value>` column, the editor shows the column's JSON as indented text, the server rejects text that isn't JSON whatever the language, and the form writes the JSON that the text holds. On a nullable column, an empty editor writes `null`.

The Settings page keeps the publisher's JSON-LD, which the website embeds in every page, as text, and edits it as JSON:

```rust
# use app::*;
use halogen::form::{CodeEditor, Form, Language, Section};

use crate::admin::pages::Settings;

/// The search engines' part of the Settings page.
fn search_engines(form: Form<Settings>) -> Form<Settings> {
    form.components((Section::new("Search engines")
        .description("The publisher's JSON-LD, which the website embeds in every page.")
        .schema((CodeEditor::new(Settings::structured_data)
            .label("Structured data")
            .language(Language::Json),)),))
}
# fn main() {}
```

## Lists and blocks

A `Repeater` edits a list of items, and each item fills in a small form of its own. The repeater binds to a `Json<Vec<T>>` column of a struct that derives `halogen::Input`, and the item form's fields bind to the struct's typed keys, such as `Speaker::name`. The server validates each item by its form's rules, with the item's own values in its conditions, and reports an item's errors under its path, such as `speakers.0.name`. An item form holds only fields that need nothing beyond the item. The boot therefore fails on a `unique`, file, relationship or `options_from` field inside one, on a `visible_to`, `editable_by` or live field, on a has-many repeater, and on a form action.

`Repeater::has_many(Meetup::agenda_items)` edits the records of a `#[has_many]` relation instead of a JSON column. The save writes them after the record, inside its transaction and through the related model's setters:

- an item that carries a record's key updates that record;
- an item without a key creates a record;
- a record that the items leave out is deleted, unless the repeater is `without_deleting()`.

The policy of the related model's resource authorizes each of these writes, and a denial rolls back the whole save. `order_column` keeps the items' order in an integer column. A has-many repeater suits a few records that only make sense with their owner. Many records, or records with a table and actions of their own, belong in a [relation manager](resources.md#relation-managers).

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
            // Each slot of the agenda is a record, which the meetup's save writes in order, and
            // starts on a five-minute mark of the printed programme.
            Repeater::has_many(Meetup::agenda_items)
                .schema(|slot: Form<AgendaItem>| {
                    slot.columns(3).components((
                        TextInput::new(AgendaItem::title).required().max_length(255),
                        TimePicker::new(AgendaItem::starts_at).required().minutes_step(5),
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

A repeater or a builder processes at most 500 items. Past that, a save that submits the list, or an edit page that loads it, fails with a `413` before a single item is validated. `max_items_for_processing` sets another limit, and `without_max_items_for_processing()` removes it. Neither is `max_items`, which is a validation rule that the user sees as an error on the field.

A `Builder` composes a list out of blocks of several types. It binds to a `Json<Vec<E>>` column of an enum that derives `halogen::Blocks`, with `#[serde(tag = "type", content = "data")]`, whose variants each hold a struct that derives `halogen::Input`. `block` declares one type of block and its form, which takes only the fields of that variant's struct. The server validates each block as it does a repeater's item, and reports its errors under a path such as `sections.0.data.title`. A newsletter issue is made of headings, stories and sponsors:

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

### Tags and pairs

Two lighter fields edit lists of text. `TagsInput` takes short texts, each a chip that the user adds with Enter and removes with its button or with Backspace, with `suggestions` that the user may go beyond. `TagsInput::separated(Meetup::keywords, ",")` keeps the tags joined in a `String`, and adds the tags typed or pasted before each separator.

- `split_keys([SplitKey::Space, SplitKey::Comma])` adds the tag typed so far on each of those keys too, and `SplitKey::Tab` on Tab while the input holds text.
- `tag_prefix("#")` and `tag_suffix(..)` show around each tag in its chip, and the value doesn't hold them. `color(Color::Info)` colors the chips.
- `min_items` and `max_items` bound how many tags the value holds, and once it holds its most, the input takes no more.
- `tag_rules([Rule::alpha_dash(), Rule::max_length(30)])` requires each tag to pass the `laravel::validation::Rule`s, as text, and the error of a tag that fails names its place, such as `topics.2`.

`KeyValue` takes pairs of text, with `key_label`, `value_label` and a placeholder for each half. `without_adding()` and `without_deleting()` leave out the buttons that add and delete a row, `without_editing_keys()` keeps the stored keys as they are, and `without_editing_values()` every value. These four shape the page alone: the server still writes whatever pairs a request sends, so a set of keys that must hold belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

```rust
# use app::*;
use halogen::Color;
use halogen::form::{Form, KeyValue, SplitKey, TagsInput, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::validation::Rule;

use crate::models::{Meetup, MeetupPolicy, Venue, VenuePolicy};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            // Topics read as the website's hashtags: one word each, split as they're typed.
            TagsInput::new(Meetup::topics)
                .suggestions(["rust", "laravel", "react", "postgres", "ai"])
                .tag_prefix("#")
                .split_keys([SplitKey::Space, SplitKey::Comma])
                .color(Color::Info)
                .max_items(6)
                .tag_rules([Rule::alpha_dash(), Rule::max_length(30)]),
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
            // The door code and the Wi-Fi stay with the community team, who open the venue.
            KeyValue::new(Venue::details)
                .visible_to(VenuePolicy::view_details)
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

A layout arranges the components it holds and writes nothing itself. Its fields are validated and written as the form's own, and when a page, a condition or a policy hides a layout, its fields go with it. `form.components((..))` and a layout's `schema((..))` take a tuple of up to 32 components, or an array or a `Vec` of one type, and a long form calls `components` again to add more. A field bound to another model's column doesn't compile, and the error points at that field, not at the whole list.

| Layout | How it shows its components |
|---|---|
| `Form::columns(2)` | In the form's own grid, each in one column unless `column_span` or `column_span_full` widens it. |
| `Section::new("Publishing")` | Under a heading, with a `description` and an `icon`, in `columns` of its own, and `collapsible` or `collapsed`. With `lazy`, a View page loads the section's entries once it scrolls into view, and with `footer_actions([SaveSectionAction])`, the edit page [saves it alone](#saving-a-section-alone). |
| `Grid::new()` | In a grid of two columns from `sm` up, of `columns(3)`, or of `Breakpoints` whose count follows the screen's width. |
| `Flex::new().from(Breakpoint::Xl)` | In a row from that breakpoint up, and under one another below it. A `Section` or a `Group` with `without_grow()` keeps the fixed width of an aside, and the others share the rest of the row, as a main column and a sidebar do. |
| `Fieldset::new("Address")` | Inside a border with a legend, in two columns from `sm` up unless `columns` sets another count, or unframed with `without_border()`. |
| `FusedGroup::new("Postal code and city")` | Fused into one control under one label, side by side in one box, in `columns` that each field spans one of unless its `column_span` says otherwise. Each field keeps its own label for assistive technology, and their errors show together under the box. |
| `Group::new()` | Without a frame, in one column or in `columns(2)`, most often so that a single condition shows and hides them together. |
| `Callout::new("..")` | None: it is a notice among the fields, with a `description`, and either a `status` that sets its color and icon or a `color` and an `icon` of its own. `footer_actions` places [form actions](actions.md#form-actions) under its description, and `control_actions` at the end of its heading's row. |
| `Actions::new().add::<LocateOnMap>()` | None: it holds [form actions](actions.md#form-actions) in a row among the fields, for actions that belong to no single field, such as "Locate on map" under a venue's address; `add_client` adds one that the browser runs alone. |
| `Tabs::new().tab(Tab::new("Profile").icon(..).schema(..))` | One tab at a time, with the open tab kept in the `?tab=` query string, and with `vertical()` the list of tabs at their side from `md` up, which turns into a strip above them below it. After a failed save, a tab shows its count of errors, which screen readers hear with its label, as "Profile, 1 error". |
| `Wizard::new().step(Step::new("Compose").description(..).schema(..))` | One step at a time, with the step kept in `?step=`, and the form submitted from the last one. When a save's errors belong to an earlier step, the wizard goes back to it. On a phone, the steps read as "Step 2 of 3". |

Every layout takes the grid options `column_span`, `column_span_full` and `column_start`. `Section`, `Grid`, `Fieldset`, `Group` and `Tabs` also take `inline_label()`: from the `sm` breakpoint up, each field they hold sets its label beside its input, in a third of the row, with the input, its helper text and its error in the other two thirds. Below `sm`, the labels return above their inputs, so a phone keeps the whole width for the input. A short form of settings reads best this way, which is how The Forge's Settings page lays out its publication's name, tagline and contact address.

A layout shows and hides with its components the way a field does: `hidden_on(Operation::Create)` leaves it off a page, `visible_when` and `hidden_when` take a [condition](#conditions), and `visible_to(UserPolicy::manage_api_tokens)` shows it only to the users whom a policy method allows. A user whom `visible_to` denies receives neither the layout nor its fields, and the server neither validates nor writes them, as The Forge's "API access" section does for anyone but an admin.

### Options of sections, tabs and wizards

A section has these styles beside its heading, description and icon:

- `aside()` puts the heading and the description beside the components, from `md` up, as a settings page does.
- `compact()` draws it tighter, as a section in a narrow column needs, and `secondary()` with less weight, on the inset surface, for what matters less than the rest.
- `persist_collapsed()` makes it collapsible and has the browser remember whether the user collapsed it, on every page that shows it.
- `header_actions(Actions::new().add::<PublishNow>())` places form actions beside its heading, and `footer_actions` under its fields.

A set of tabs opens the tab at `active_tab(2)`, counted from one, when the URL names none, and `persist_tab()` has the browser remember the tab that the user opened, for their next visit. `without_container()` leaves out the box around the tabs, for tabs inside a section. A tab shows a `badge`, in a `badge_color`, and `badge_count(User::categories)` counts the items that a relationship field of the tab holds, as the user picks them.

A wizard lets the user open any step from its list with `skippable()`, or on one page alone with `skippable_on(Operation::Edit)`, as an issue that exists has been through every step. `start_on_step(2)` opens that step when the URL names none, `submit_label("Schedule")` words the last step's submit button, and `completed_icon(Icon::CircleCheck)` marks the steps that the user completed.

### The form's width and contents

A form fills the page's content width, as its relation managers below it do, and its sections stand without a card around them. `form.max_width(Width::FourExtraLarge)` bounds a short form whose fields would otherwise stretch across a wide screen. `form.table_of_contents()` lists the headings of the form's sections above them, as links that jump to each one, for a long form such as an article's.

A post is written in a wide column beside an aside that keeps when and where it runs in view, and its form opens with the list of its sections. A venue's address sits in a fieldset, with its postal code and city fused into one control and the action that finds the address on the map:

```rust
# use app::*;
use halogen::form::{
    Actions, Breakpoint, Breakpoints, DateTimePicker, Fieldset, Flex, Form, FusedGroup, Grid, Group, Section, Select,
    TextInput, Toggle, field,
};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon};

use crate::admin::actions::{LocateOnMap, PublishNow};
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
        form.table_of_contents().components((Flex::new().from(Breakpoint::Xl).schema((
            Section::new("Content").schema((
                TextInput::new(Post::title).required().max_length(255).autofocus(),
                Grid::new().columns(two_from_md()).schema((
                    Select::new(Post::stage).enum_options().default(Stage::Draft),
                    Select::belongs_to_many(Post::tags, Tag::name),
                )),
            )),
            Group::new().without_grow().schema((
                Section::new("Publishing")
                    .description("When and to whom readers see the post.")
                    .icon(Icon::Send)
                    .compact()
                    .collapsible()
                    .header_actions(Actions::new().add::<PublishNow>())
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
                Section::new("Search engines")
                    .icon(Icon::Search)
                    .compact()
                    .collapsed()
                    .schema((TextInput::new(Post::seo_title).label("SEO title").max_length(255),)),
            )),
        )),))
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
                // Read together on an envelope: the postcode, then the city.
                FusedGroup::new("Postal code and city").columns(3).schema((
                    TextInput::new(Venue::postal_code).integer().length(6),
                    TextInput::new(Venue::city).required().max_length(100).column_span(2),
                )),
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

### Content among the fields

A few components show something among the fields and write nothing. Each takes the grid options, `hidden_on`, `visible_when` and `hidden_when`:

| Component | What it shows |
|---|---|
| `EmptyState::new("No sponsor yet")` | A placeholder for something that has nothing to show yet, with a `description` and an `icon`. |
| `prime::Text::new("..")` | A line of text, in the muted color unless `color` sets one. |
| `prime::Icon::new(Icon::Lock)` | An icon, decorative unless `label` says what it means, which assistive technology reads and a tooltip shows. |
| `prime::Image::new(url, alt)` | An image with its text alternative, or `prime::Image::decorative(url)` one that assistive technology passes over, at its column's width unless `width` and `height` set its size. |
| `prime::UnorderedList::new([..])` | A bulleted list of lines, such as what to check before a step. |

The primes live in `halogen::form::prime`. A [callout](#layouts) suits a notice that needs a heading and a status, and an [entry](entries.md#entries-in-forms) a value of the record.

### Wizards

A `Wizard`'s "Next" sends the step's fields to the form's own `store` or `update` route as a [Precognition](https://laravel.com/docs/precognition) request. The server authorizes it as it would the save, validates only those fields, and stops before any write. Precognition requests are throttled to 60 a minute per user. A form with a wizard shows its buttons in the wizard's last step, instead of in the [sticky bar](resources.md#saving-the-form) that other forms have. An editor composes a newsletter issue, then schedules it for a time to come, after the checks that a sent issue can't take back; the mailing alone marks an issue sent, so the status shows that step without offering it:

```rust
# use app::*;
use halogen::form::prime::UnorderedList;
use halogen::form::{
    Callout, Date, DateTimePicker, Form, MarkdownEditor, MarkdownEditorTool, Operation, Radio, Step, TextInput, Wizard,
    field,
};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Status};

use crate::models::{Issue, IssuePolicy, IssueStatus};

#[halogen::resource(model = Issue, policy = IssuePolicy, record_title_attribute = Issue::subject)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((Wizard::new()
            .skippable_on(Operation::Edit)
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
                        UnorderedList::new([
                            "Send a test issue to yourself and read it on a phone.",
                            "Check that every story's link opens.",
                        ]),
                        Radio::new(Issue::status)
                            .enum_options()
                            .disable_option_when(|status| status == "sent")
                            .inline()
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

On the edit page, a section with `SaveSectionAction` among its `footer_actions` shows a Save button under its fields. The button sends that section's fields alone, with the version the page opened at, through the same update as the page's own save, with its policy, validation, hooks, [version check](resources.md#stale-saves) and toast. The other fields keep the user's changes in the form, unsaved, and the page stays on the record. A staff member's settings are laid out as a list of tabs, and the password, typed twice, saves on its own while changes to the profile wait:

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
    /// The password typed again, which nothing stores.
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

Laravel for Rust's validator runs every rule of a field, on the server:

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

`validation_attribute("stream address")` names the field in its messages, and `validation_message(RuleKind::Unique, "..")` rewords the messages of one kind of rule. A `regex` or `not_regex` pattern that doesn't compile stops the panel's boot. A rule that needs the acting user or the record belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

The browser's own validation is off in every form of the panel, so the user never meets its bubbles, in the browser's words and language. The server's errors show under their fields, each linked to its input for screen readers, and the page moves the focus to the first one. The browser still knows a field's `required`, its length limits, its `pattern`, a number's bounds and step, and the input's type, which assistive technology announces and mobile keyboards follow. A `regex` reaches the browser as a pattern compiled with JavaScript's `v` flag, so anchor the pattern, and escape a `-` that ends a character class. While a save is under way, its button shows a spinner over its label, keeps its width, and stays focused but disabled, so the form can't be submitted twice.

The Forge's top-level categories never share a name, a category's slug keeps clear of the website's own paths, and a staff member types a password twice, the second time into a confirmation that no column stores:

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
    /// The password typed again, which nothing stores.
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

A field with `live_validation()` asks the server about its value as soon as the user leaves it after a change, so its error appears before the form is submitted, as a category's taken slug or a staff member's taken email does in the sample above. The question is a [Precognition](https://laravel.com/docs/precognition) request to the form's own `store` or `update` route, naming that one field. The server authorizes it as it would the save, validates the field by all its rules, `unique` included, against the values that the save would send, and stops before any write. A [current password](#masks-suggestions-and-copying) waits for the save, so that the questions never spend its budget of guesses.

- The browser holds requests back while the user moves quickly between fields, and sends none for a value that the server has already seen.
- A field that the user hasn't changed sends nothing.
- A field's error clears as soon as the server accepts its changed value.

`FormDefaults::new().live_validation()` makes every field of the panel's forms validate this way (see [The panel's form defaults](#the-panels-form-defaults)), and a field's `without_live_validation()` leaves that field to the save. Live validation runs on resources' create and edit pages, in a relation manager's form and on schema pages, whereas an action's modal leaves its fields to the run. The requests are throttled together with the other Precognition requests, at 60 a minute per user.

## Who sees and changes a field

A field shows on the create, edit and View pages to everyone who opens them, and the create and edit pages let them change it. These options narrow that:

| Option | Effect |
|---|---|
| `hidden_on(Operation::Edit)`, `visible_on(Operation::View)` | Leaves the field off one of the three pages, or off every page but one. |
| `disabled()`, `disabled_on(Operation::Edit)` | Disables the field on every page, or on one. |
| `read_only()` | Shows the value, and offers no way to change it. |
| `visible_to(PostPolicy::feature)` | Shows the field to the users whom the policy method allows, and to nobody else. |
| `editable_by(PostPolicy::publish_posts)` | Shows the field to everyone, and lets only the users that the policy method allows change it; everyone else sees it read-only. |

On a page that hides it, disables it or shows it read-only, a field submits nothing, and the server neither validates nor writes whatever the request sends for it. An edit keeps the record's value, and a create leaves the column to its database default or to a hook. `visible_to` and `editable_by` take a `#[policy]` method without a record, which the server calls both as it builds the page and as it validates. A user whom `visible_to` denies receives neither the field nor its value on any page, nor in another resource's [option form](#creating-and-editing-the-related-record-in-place). A create page's URL [fills](resources.md#linking-to-a-resources-pages) only the fields that the user sees and may change.

A post's fee, grouped as the magazine's invoices write đồng, shows to admins alone, a contributor sees the post's category without changing it, and the post's policy decides who publishes it and who features it:

```rust
# use app::*;
use halogen::form::{Checkbox, Form, Money, Select, TextInput, Toggle};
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
                .mask(Money {
                    thousands: ',',
                    decimal: '.',
                    precision: 0,
                })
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

### Values that no page shows

`Hidden` writes a value that no page shows: its default from the create page, and the record's own value from the edit page. It still comes from the browser like any other input, though, so the user can change it.

A value that the user may not choose, such as a post's author, takes `Hidden::fill_on_create` instead. `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes what the closure returns for the user who creates the record, whatever the input holds.

- No page shows or sends it, and an update leaves the column as it is. Another field of the same column can show the value on the edit and View pages, as the read-only author select of [Relationships](#relationships) does, hidden on the create page.
- It counts as a default for a column that the model requires.
- The closure takes the panel's user type, and a closure of another type is a server error when a create runs.

A check that needs the user together with the submitted values belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

### Disabling the whole form

A form can stop changing its record altogether. `Form::disabled_when(condition)` takes a [condition](#conditions) over the stored record that the edit page opens, as in `form.disabled_when(field(Post::published).is_true())`. While the condition holds, the edit page shows every field read-only, and an update writes none of them. The create page has no record yet, so it never disables the form.

A resource's [`form_locked`](resources.md#locking-the-form) locks the form the same way, deciding from the record and the user. It shows a warning that says why above the fields, and refuses the update with that reason, which suits a lock that the user should understand, such as The Forge's sent issues.

Either way, the form's schema says that it is locked, and the page leaves out its Save, its ⌘S or Ctrl+S shortcut and its autosave, so that the user is never offered a save that the server refuses.

## Conditions

A condition reads the form's values and decides, as the user types, whether a field shows, is required or is disabled: `visible_when`, `hidden_when`, `required_when` and `disabled_when` each take one. A condition starts from `halogen::form::field`, and combines with others through `and`, `or`, and `not` or `!`. What a condition can ask depends on the column's type, so one that the column doesn't support fails to compile, with a note that names the columns that do:

| Condition | On columns of | Holds when the field's value |
|---|---|---|
| `field(Issue::status).eq("scheduled")`, `field(Post::stage).is_in(["in_review", "ready"])` | Every type | Equals the value, or one of the values. A list matches `is_in` when any of its items does. |
| `field(Post::cover).filled()`, `field(Post::cover).blank()` | Every type | Has content, or has none. `null`, blank text, an empty list and an empty object are blank, while `false` and `0` are filled. |
| `field(Post::published).is_true()` | `bool` | Is `true`. |
| `field(Meetup::capacity).gt(100)`, `gte`, `lt`, `lte` | Numbers, `Timestamp`, `civil::Date` and `civil::DateTime`, and their `Option`s | Is above, at least, below or at most a value, or the value of another field, as in `field(Meetup::reserved_seats).gte(field(Meetup::capacity))`. |
| `field(Post::title).contains("Rust")`, `field(Meetup::stream_url).starts_with("https://")` | `String`, `Option<String>` | Contains the text, or starts with it, case-sensitively. |
| `field(Meetup::languages).count_gt(1)` | Lists | Holds more items than the count. |

The column's type also bounds what a comparison takes. A number compares with a number of any type or with a number field, and a date with a value or a field of its own type, such as `field(Post::published_at).lt(Timestamp::now())`, so comparing a number with a date, or an instant with a calendar date, doesn't compile. A field without a value compares with nothing: every comparison fails for it, and the comparison's `not` holds. A select's value compares as the text it submits, so `eq("ready")` matches the `Stage::Ready` option, while a select of numbers compares as numbers.

Each condition is evaluated twice: by the browser while the user edits the form, with no request and no code of yours to run, and by the server as it validates. A field that a condition hides or disables is neither validated nor written, and the other conditions read it as `null`. When conditions read each other in a cycle, even through a field that a comparison reads, the panel fails to boot.

A condition on a layout shows and hides every component in it, as the `Group` below does with an online meetup's stream, whose address must start with `https://`. A `Callout` with a condition shows its notice only while the condition holds, as the meetup's warns once the sponsors' seats take up the whole capacity:

```rust
# use app::*;
use halogen::Status;
use halogen::form::{Callout, Form, Group, Money, Select, TextInput, Toggle, field};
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
            // Only a paid meetup has a price, a whole number of thousands of đồng.
            TextInput::new(Meetup::price)
                .mask(Money {
                    thousands: ',',
                    decimal: '.',
                    precision: 0,
                })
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

### Keeping a hidden field's value

`dehydrated_when_hidden()` keeps a field's value while a condition hides it. The form submits the value, the server validates and writes it as it would a shown field's, and the other conditions read it. This suits a value that a later choice only puts out of sight, which the record keeps for when the choice changes back. The option covers conditions alone: a field that its page hides, or that is disabled or read-only, still submits nothing.

## Derived and transformed values

A field's value doesn't always come straight from what the user typed. It can follow other fields as the user types, and it can change shape on its way to the database and on its way back to the page.

### Following other fields

`derive_from(Category::name, Derive::Slug)` fills a `TextInput` or a `Textarea` from another text field as the user types, until the user edits it:

| `Derive` | The value it fills in |
|---|---|
| `Derive::Slug` | A URL slug of the other field |
| `Derive::Copy` | The other field as it is |
| `Derive::Lowercase`, `Derive::Uppercase` | The other field in one case |
| `Derive::Trim` | The other field without the whitespace around it |

`derive_from_template((Post::title, Post::excerpt), "{}: {}")` fills it from several fields. Each `{}` takes the next column's value, or nothing while that field is empty, and `{{` and `}}` write braces. A template whose `{}` don't match its columns one for one fails the boot.

The browser derives the value, and the server validates it like any other. A field whose value, as the page opens, differs from what it would derive, such as a slug edited before, starts out edited. A `ClientAction::set` beside the field derives it again on request, such as after a rename (see [Actions beside a field](#actions-beside-a-field) and [Form actions](actions.md#form-actions)).

### On the way to the database and back

A submitted value takes these steps on its way to the database:

1. The field's [stripping and trimming](#trimming-and-stripping) clean its text.
2. `dehydrate_state(|value| ..)` steps rewrite the JSON value that the form sends, as The Forge lowercases a subscriber's email.
3. The field's [rules](#validation) validate it.
4. `mutate_dehydrated_state(|email: String| ..)` hooks change the valid value, typed as its column's value.
5. The resource writes it through the model's setter, or, for an [extra input](resources.md#extra-inputs), hands it to the resource's hooks.

A value takes these steps on its way to the create, edit and View pages:

1. `after_state_hydrated(|name: String| ..)` hooks change the value, typed as its column's value: the record's stored value on the edit and View pages, the value of an extra input that the record carries, and the field's [default](#defaults) on the create page.
2. `format_state(|value| ..)` steps rewrite the JSON value that the page shows, such as cents shown as a price.

Calling any of these four again adds a step after the earlier ones. A typed hook whose type isn't the column's fails the boot, and a stored value that doesn't read as the column's type is a server error when the hook runs.

A change to several values at once, which reads the whole form and the record, belongs in the resource's [`mutate_before_create`, `mutate_before_save` and `mutate_before_fill`](resources.md#changing-the-forms-data) hooks. A value that the form carries without showing it is a [`Hidden`](#values-that-no-page-shows) field's.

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

A live field lets the server adjust the form while the user fills it in, so that the form can complete or correct its fields from the database as the user goes. `after_state_updated` makes a field live. When the user changes the field, the browser sends the form's state to the server, which runs the hook and answers with what the hook changed. The hook is an `async fn`, or an async closure such as `async |state: &mut FormState<Meetup>, user: &User| { .. }`, that takes the form's `FormState` and the panel's user and returns `laravel::Result<()>`.

Once the organiser picks a meetup's venue, The Forge fills in the capacity from the room's:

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

Through `FormState`, a hook reads and changes the form as the browser holds it, one typed column at a time:

| Method | What it does |
|---|---|
| `get(Meetup::venue_id)` | Returns the field's value, typed as its field writes it, or `None` when the state holds no value that fits the column, as for a field hidden from the user. An empty `Option` column reads `Some(None)`. |
| `set(Meetup::capacity, 120)` | Sets the field's value, which the page shows as if the user had typed it. |
| `set_options(Meetup::level, [(Level::Open, "Open to all")])?` | Swaps the options that a select offers, server-loaded ones included. A save still checks the choice against the select's own options, so the swap can narrow them but never widen them. |
| `set_hidden`, `set_required`, `set_disabled` | Hides, requires or disables the field on the page, or undoes it. A field that a hook hides or disables submits nothing, and one that it requires gains its [mark](#the-required-mark). |
| `operation()` | Returns the page that the form is on: `Operation::Create` or `Operation::Edit`. |

How often the state goes out is the field's choice:

- `live()`, the default, sends it each time the value changes.
- `live_on_blur()` sends it once the user leaves the field after changing it.
- `live_debounced(Duration::from_millis(500))` sends it once the value has stopped changing for that long, which suits a text input.

These options do nothing on a field without `after_state_updated`.

The state goes to `{panel}/{resource}/form-state`, a route that writes nothing and authorizes a request as the page's save would: on the create page with the policy's `create`, and on the edit page with its `update` of the record, inside the resource's query scope. A user who may not save the form gets a `403`, and a record outside the scope is a `404`. The hook reads only the fields that the page shows the user, and what it sets reaches only the fields that the user may change, so a field that the user may not change isn't live for them. These requests share the throttle of [live validation](#validating-as-the-user-goes), at 60 a minute per user.

The page keeps the user's edits and the saves in order:

- A field that the user edits while a change is on its way keeps what they typed.
- The page drops an answer that a later change or a save has overtaken.
- A save first sends a change that is still waiting out its debounce, and goes once the changes before it are answered, so the form saves what the hook set. A change waits for a running save the same way.

A hook only changes what the page shows. The save still validates by the fields' own rules and conditions, which the server evaluates again. A field that a save must leave out or require therefore takes `visible_when`, `disabled_when` or `required_when`, and the hook sets the values that those conditions read. A [condition](#conditions) shows or hides a field without any request, which a hook can't do.

Only a resource's create and edit forms send their state. A live field in an action's modal, on a schema page, in the dashboard's filters, in a relation manager's form, or in a repeater's or a builder's item fails the boot. A test changes a live field as the browser does and asserts on what its hook set (see [Live fields](testing.md#live-fields) in the testing guide).
