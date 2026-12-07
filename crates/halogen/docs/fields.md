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

Fields are the inputs of a form, and each one writes a column of the record. A resource lists its fields in its `form` function. The panel builds the create and edit pages from that list, and the View page shows the same fields read-only, unless the resource declares an [infolist](entries.md) for it. The same fields build three more kinds of form: the [modal of an action](actions.md#modals-and-input), a [schema page](panel.md#schema-pages) and the [filters of a dashboard](panel.md#dashboard-filters). There, a field binds to a typed key of a struct that derives `halogen::Input`, where in a resource it binds to a column of the model. A resource's form can bind such keys too, as [extra inputs](resources.md#extra-inputs), for a value that no column stores, such as a password typed a second time. Fields share the form with three other kinds of component: [form actions](actions.md#form-actions), which work on the values before anything is saved; [entries](entries.md#entries-in-forms), which display a value and write nothing; and [content](#content-among-the-fields), such as a line of text, an image or an empty state.

A field names its column with a typed value, such as `Post::title`, and never with a string. It compiles only on the column types that it knows how to edit, so `Toggle::new(Post::title)` is a compile error, and the error's note lists the fields that take a `bool`.

What a form writes is the server's decision. Every rule of a field joins the server's validation, and each error appears under its field, worded by the server. The field decodes its input as the Rust type of its column, so a value of another type is an error on the field and never reaches the database. The value then goes through the model's setter, which runs the model's hooks and events as any other write does. A column of your own type works with the fields that write any column, such as `Select` and `Hidden`, once the type implements `halogen::form::FormValue`, which decodes it from the JSON input.

A create must give a value to each column that the model requires: every column that is neither an `Option` nor `#[default]`, nor the key, nor a timestamp. At boot, the panel checks that each of these columns has a field that is required on create, that has a [default](#defaults), or that is [filled on create](#values-that-no-page-shows).

The page first walks through what the fields edit, from one line of text to a list of blocks, then the layouts that arrange them. It ends with what every field can do: validate its value, show itself to some users only, follow conditions, transform its value on the way in and out, and let the server adjust the form while the user fills it in.

## Available fields

| Field | Binds to | Options of its own |
|---|---|---|
| `TextInput` | `String`, an integer, a float, a `Decimal`, an IP address or a `PasswordHash`, or an `Option` of any of them but `PasswordHash` | `email`, `password`, `revealable`, `current_password`, `tel`, `url`, `numeric`, `integer`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`, `prefix_action`, `suffix_action`, `copyable`, `autocomplete`, `mask`, `default`, `default_with`, `trim`, `without_trim`, `strip_characters`; on text, `datalist` and `autocapitalize`; on a number or a `Decimal`, `min_value`, `max_value`, `step`, `multiple_of`, `gt`, `gte`, `lt`, `lte`; the [text rules](#validation) |
| `Textarea` | `String`, `Option<String>` | `rows`, `cols`, `autosize`, `disable_grammarly`, `default`, `default_with`, `trim`, `without_trim`, `strip_characters`, the text rules |
| `Select` | Any column that a form writes: text, a number, `bool`, an enum, or a list such as `Json<Vec<String>>` | `options`, `option_groups`, `enum_options`, `descriptions`, `icons`, `disable_option_when`, `options_from`, `default`, `default_with`, `searchable`, `search_debounce`, `loading_message`, `searching_message`, `no_search_results_message`, `no_options_message`, `search_prompt`, `without_selectable_placeholder`, `position`, `without_option_label_wrapping`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`; on a list, `multiple`, `reorderable`, `min_items`, `max_items`, `max_items_for_processing`; on a `bool`, `boolean`; in a list's items, `disable_options_when_selected_in_sibling_repeater_items` |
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
| `FileUpload` | A path, a `String`, or a list of them, or an `Option` of one | `disk`, `directory`, `visibility`, `image`, `avatar`, `image_editor`, `image_editor_aspect_ratios`, `circle_cropper`, `automatically_crop_to`, `automatically_resize_to_width`, `accepted_file_types`, `min_size_kb`, `max_size_kb`, `image_dimensions`, `image_aspect_ratio`, `downloadable`, `openable`, `without_previews`, `without_deleting`, `without_pasting`, `panel_layout`, `max_parallel_uploads`, `store_file_names_in`, `file_name_using`; on a list, `min_files`, `max_files`, `reorderable`, `reorderable_with_buttons`, `append_files` |
| `RichEditor` | HTML in a `String`, or TipTap JSON in a `Json<Value>`, or an `Option` of one | `toolbar_buttons`, `disable_toolbar_buttons`, `floating_toolbars`, `text_colors`, `without_sticky_toolbar`, `min_height`, `max_height`, `resizable_images`, `link_protocols`, `plugin`, `custom_block`, `mentions`, `merge_tags`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_visibility`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` |
| `MarkdownEditor` | `String`, `Option<String>` | `toolbar_buttons`, `disable_toolbar_buttons`, `min_height`, `max_height`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb`, `default`, `default_with`, the text rules |
| `CodeEditor` | `String`, `Json<Value>`, or an `Option` of one | `language`, `default` |
| `TagsInput` | A list of text, or with `TagsInput::separated(column, ",")` a `String` | `suggestions`, `tag_prefix`, `tag_suffix`, `split_keys`, `color`, `min_items`, `max_items`, `tag_rules`, `reorderable`, `reorderable_with_buttons`, `max_items_for_processing`, `trim`, `without_trim`, `strip_characters` |
| `KeyValue` | `Json<BTreeMap<String, String>>`, or an `Option` of one | `key_label`, `value_label`, `key_placeholder`, `value_placeholder`, `without_adding`, `without_deleting`, `without_editing_keys`, `without_editing_values` |
| `Repeater` | A `Json<Vec<T>>` of a struct that derives `halogen::Input`, or an `Option` of one | `schema`, `simple`, `table`, `grid`, `compact`, `item_label`, `item_numbers`, `without_item_label_truncation`, `add_action_label`, `add_action_alignment`, `add_between`, `min_items`, `default_items`, `max_items`, `cloneable`, `collapsible`, `collapsed`, `without_reordering`, `reorderable_with_buttons`, `without_adding`, `without_deleting`, `requires_delete_confirmation`, `extra_item_actions`, `max_items_for_processing`, `without_max_items_for_processing` |
| `Repeater::has_many(Meetup::agenda_items)` | No column: a `#[has_many]` relation | Those of `Repeater`, and `order_column` |
| `Builder` | A `Json<Vec<E>>` of an enum that derives `halogen::Blocks`, or an `Option` of one | `block`, whose type takes `label`, `icon`, `group` and `max_items`; `block_picker_columns`, `block_picker_width`, `searchable`, `block_icons`, `without_block_numbers`, `without_block_label_truncation`, `block_previews`; and the repeater's `add_action_label`, `add_action_alignment`, `add_between`, `min_items`, `max_items`, `cloneable`, `collapsible`, `collapsed`, `without_reordering`, `reorderable_with_buttons`, `without_adding`, `without_deleting`, `requires_delete_confirmation`, `max_items_for_processing` and `without_max_items_for_processing` |

An [extra input](resources.md#extra-inputs) of the resource takes the same fields as a column of its Rust type: `TextInput::new(StaffInput::password_confirmation)` binds to a `String`. The form validates the extra input and hands its value to the resource's hooks, and the record never stores it.

A [custom field](plugins.md#custom-fields-columns-and-entries) covers what no built-in field does. A Rust type names its control and types its props, and your asset module draws the control, either as a component of the panel's [renderer](renderers.md), a React component with `halogen-react`, or as a framework-free custom element, which any renderer hosts. In both cases the panel draws the label, the required mark, the helper text and the error around it, and the server validates the field, evaluates its conditions and writes its value as it does for a built-in one.

## Options of every field

These options apply to every field, whatever it edits. They name it, explain it and place it in the form:

| Option | Effect |
|---|---|
| `label("Starts")` | The text above the field, or a key of the application's [catalog](panel.md#languages), which the field reads in the request's locale. Without it, the field reads its column's name in sentence case, so `published_at` becomes "Published at". |
| `hidden_label()` | Takes the label off the screen while screen readers still read it. |
| `inline_label()` | Puts the label beside the input rather than above it, from the `sm` breakpoint up. On a layout, `inline_label()` does so for every field inside. |
| `without_required_mark()` | Leaves the mark off the label of a required field, which stays required. |
| `placeholder` | The text that an empty input shows. |
| `helper_text`, `hint`, `hint_icon`, `hint_color`, `hint_icon_tooltip` | Text under the field, and a short note at the end of the label's row, with an icon, a color and a tooltip on the icon. |
| `after_label(Slot::..)`, `below_content(Slot::..)` | Text or an icon after the label, and text, an icon or a character count under the input. |
| `autofocus()` | Focuses the field when the page opens. When several fields ask, the first one wins. |
| `column_span(2)`, `column_span_full()`, `column_start(2)` | Where the field sits in its grid (see [Layouts](#layouts)). |

Options that show an icon, such as `hint_icon`, `prefix_icon` and `on_icon`, take a `halogen::Icon`: a lucide icon such as `Icon::Globe`, or an icon that the application's asset module registers, such as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)). Options that set a color take a `halogen::Color`, such as `Color::Info`.

The rest of what every field takes has a section of its own: its [default](#defaults), the [rules](#validation) beyond those of text, numbers and dates, [validation as the user goes](#validating-as-the-user-goes), [who sees and changes it](#who-sees-and-changes-a-field), its [conditions](#conditions), the [transforms](#derived-and-transformed-values) of its value and its [live hook](#live-fields).

### The required mark

A field that the page requires ends its label with a mark: an asterisk, which screen readers skip, then the word "required", which only screen readers read. The mark follows what the page requires at the moment. A `required()` field carries it on every page and a `required_on(Operation::Create)` field on the create page only, while a field that a [condition](#conditions) or a [live hook](#live-fields) requires gains and loses it as the user fills the form in.

The input also carries the `required` attribute, so that assistive technology announces it, and the check itself remains the server's, not the browser's. A field with a hidden label shows no mark, and `without_required_mark()` drops it where the requirement goes without saying.

### Hints, helper text and slots

`helper_text` and `hint` take plain text or a `halogen::form::Text`. `Text::markdown("Starts with `https://`")` has the server turn Markdown, with its links, emphasis, code and lists, into HTML, and pass that HTML through the [rich editor's](#the-rich-editor) allow-list before any page gets it, so a `<script>` or a `javascript:` link in it never renders. A single paragraph of Markdown shows as a plain line. `hint_color` colors the hint and its icon, and `hint_icon_tooltip` puts a tooltip on the icon that the keyboard reaches as well as the pointer. Screen readers read the helper text and the hint as the input's description.

Slots, from `halogen::form::Slot`, add more around the field. `after_label` puts one after the label, before the hint, and `below_content` puts one under the input, after the helper text. Every call adds another slot.

- `Slot::text(..)` holds text or Markdown and `Slot::icon(..)` an icon, and either takes `with_icon` and `color`.
- `Slot::character_count()` counts the characters of the value as the user types, against the field's `max_length` if it has one, as in "42 / 500", and turns red once past it. It fits only under the input, so `after_label(Slot::character_count())` panics while the panel builds the form.

The canonical URL of a post explains in Markdown, in the information color, that only the import sets it, with a tooltip on its lock that gives the reason, and the excerpt counts its characters toward 500:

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

A field can carry [form actions](actions.md#form-actions), which act on the form's current values before any save. Where the action sits sets its look, and its kind sets where it runs:

- `hint_action::<A>()` puts an action that runs on the server at the end of the label's row, as the test email beside the contact address on The Forge's Settings page does. `hint_client_action` puts one there that runs in the browser alone, such as "Generate from name" beside a slug, or a copy to the clipboard.
- Inside a `TextInput`'s box, `prefix_action` and `suffix_action` place server actions before or after the input, and `prefix_client_action` and `suffix_client_action` place browser actions.

The action shows whenever its field does. A category's slug can take the slug of its name again on request, and an admin regenerates a staff member's API token, then copies it:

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

To copy a field's own value, no action is needed: [`copyable()`](#masks-suggestions-and-copying) gives a `TextInput` its copy button.

### The panel's form defaults

Three behaviors apply to every field of the panel's forms. `Panel::form_defaults(FormDefaults::new()..)` changes them for the whole panel, and a field's own option overrides both (see [Form defaults](panel.md#form-defaults)):

| By default | For the whole panel | For one field |
|---|---|---|
| A text field [trims](#trimming-and-stripping) its value | `FormDefaults::new().without_trim()` | `trim()`, `without_trim()` |
| A date and time picker shows the [seconds](#dates-and-times) | `FormDefaults::new().without_seconds()` | `seconds()`, `without_seconds()` |
| A field is validated when the form is saved | `FormDefaults::new().live_validation()` | `live_validation()`, `without_live_validation()` ([Validating as the user goes](#validating-as-the-user-goes)) |

The Forge's panel sets every time to the minute with `FormDefaults::new().without_seconds()` and keeps the other two.

## Defaults

A field whose row in the [table of fields](#available-fields) lists `default` opens the create page holding a value, unless the page's URL [fills the field](resources.md#linking-to-a-resources-pages). If a create's input leaves the field out, the create writes that value. The user changes it like any other.

- `default(value)` gives everyone the same value, as every post starts as a draft.
- `default_with(|user: &User| ..)` works the value out as the create page opens, from the user who opens it and from anything else known at that moment, such as the time. The closure takes the panel's user type and returns a value that the column takes, so returning `None` leaves an `Option` column empty.

The field's [`after_state_hydrated`](#on-the-way-to-the-database-and-back) hooks run on the default when the create page opens, as they run on the stored value when the edit page opens. A value that the user doesn't choose, such as the author of a post, isn't a default: [`Hidden::fill_on_create`](#values-that-no-page-shows) writes it, and no page shows it.

The Forge's newsletter goes out on Monday mornings, so an issue opens scheduled for 08:00 on the coming Monday, in the newsletter's time zone:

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

When a `default`'s value isn't one the column takes, and the field's types haven't already stopped it from compiling, the panel's boot stops. A `default_with` that returns a value the column doesn't take is a server error when the create page opens, as is a `default_with` closure over another user type than the panel's.

## Text

A `TextInput` edits one line of text. `email()`, `tel()` and `url()` turn it into an input of that kind, whose format the server checks, and `password()` hides the characters as the user types. On a text column, `numeric()` and `integer()` ask for a number that the column stores as text.

On a number column, the field is a number input. Each Rust integer type, from `i8` to `u64` and `usize`, takes whole numbers only, and the bounds are written in the column's own number type: `min_value(1)` on an `i32` column, `min_value(0.5)` on an `f64` one. `step` only sets how much the browser's arrows add, while `multiple_of` has the server check the step, and `gt`, `gte`, `lt` and `lte` compare the number with that of another number field. JavaScript holds integers exactly only up to 2<sup>53</sup>, so a larger one, such as a big `u64` key, travels to the browser as text, and every field and filter reads it back in either form.

Some column types shape the input on their own:

- A `laravel::numeric::Decimal` column, such as a price, takes text that reads as a number and keeps the digits as typed, so no float rounds them along the way. The value travels as text, as in `"19.99"`, its bounds and step are written as `f64`, as in `min_value(0.01)`, and a table column shows it in a currency with [`money("EUR")`](columns.md#text-columns).
- An `IpAddr` column requires an IP address of either version, while an `Ipv4Addr` or an `Ipv6Addr` column requires one of its own version.
- A `PasswordHash` column always gets a password input. The column's setter hashes the text, and the input never shows what the record holds. The edit page writes no blank password, so a user who leaves the input empty keeps the current one. `revealable()` adds a button that shows what was typed.

A `Textarea` edits several lines. `rows(3)` sets how many lines show and `cols(60)` how many characters wide the box is, and `autosize()` grows the box with its text so that it never scrolls. `disable_grammarly()` keeps the Grammarly browser extension out of the box, for text that it would harm, such as code or a template. `TextInput`, `Textarea` and `MarkdownEditor` take the text rules listed under [Validation](#validation).

Most of the text options appear in a venue's form, and a post's excerpt grows with its text and counts its characters as the writer types:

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

A text `prefix` or `suffix`, such as `/categories/` before a slug or `₫` after a price, sits on a muted add-on apart from what the user types, whereas a `prefix_icon` or a `suffix_icon` sits inside the input's box.

### Masks, suggestions and copying

A mask shapes the text as the user types it, and the server still validates whatever arrives:

- `mask(Money { thousands: ',', decimal: '.', precision: 0 })` on a number column groups the thousands once the input loses focus, as in `1,250,000`, keeps `precision` digits after the decimal separator, and opens a phone's number keyboard. The input writes the JSON number behind the text, so the column's rules check a number, and the text `"1,250,000"` sent as is fails as any text in a number field does.
- `mask(Pattern::new("ISSN 9999-9999"))` on a text column types the pattern's fixed characters for the user and refuses a character that doesn't fit its place: `9` stands for a digit, `a` for a letter and `*` for either. The server requires the whole text to match the pattern.

A mask of the wrong kind doesn't compile: `Money` takes a number column and `Pattern` a text one.

Three options help the user fill in a text input:

- `datalist([..])` suggests values as the user types, drawn by the browser, and the user may type anything else.
- `autocapitalize(Autocapitalize::Words)` tells a phone's keyboard what to capitalize, such as each word of a city's name, or with `Autocapitalize::None`, nothing at all, for a code or a handle.
- `autocomplete(Autocomplete::AddressLevel2)` names what the browser may fill in from what it knows, with the HTML standard's tokens as a typed enum, from `Autocomplete::Name` to `Autocomplete::Url`. A password input fills `new-password` unless told otherwise.

`datalist` and `autocapitalize` compile on a text column only.

`copyable()` places a button after the input that copies the value and confirms it with a toast, as on The Forge's venue phone number.

`current_password()`, on a password input, asks for the user's current password, as a profile page does before the email address changes. The input fills `current-password`, and whenever the user types something, the server checks it against their password, within the same budget of five guesses a minute as the panel's [password update](panel.md#authentication-pages). A wrong password is an error on the field, and an empty one passes, so a page that needs the password only in some cases adds the `required` rule for those cases, as The Forge's profile page does once the email address changes.

Each of these options compiles only where it makes sense: `revealable` and `current_password` after `password()`, `copyable` without it, since a password gets no copy button, and the number options on a number or a `Decimal` column.

### Trimming and stripping

Pasted text often brings stray spaces with it. That's why `TextInput`, `Textarea` and `TagsInput` trim the whitespace at both ends of their text, and of each tag, on the server, before the form validates it. The spaces around a pasted headline or address never reach the database, and a title of spaces alone counts as no value, so `required` fails on it. On an `Option` column, text that trims to nothing is stored as `None`, as an empty input is. The Forge's post titles and subscriber addresses are trimmed this way without any option.

- `without_trim()` keeps one field's whitespace, for text where it matters, and `trim()` trims one field in a panel whose [form defaults](#the-panels-form-defaults) turn trimming off. A password is never trimmed, since its spaces are part of it.
- `strip_characters([",", " "])` removes each listed character wherever it appears in the text, before the trim, as for a number typed with separators. Each call adds to the characters of the earlier calls.

Both run first on the value's [way to the database](#derived-and-transformed-values), ahead of the field's `dehydrate_state` and its rules, so the rules see the cleaned text.

### Colors

A `ColorPicker` edits a color that a text column stores as CSS text. Its input holds the text, beside a swatch that opens a picker with a color area, a hue slider and the field's swatches. An empty input shows the swatch crossed out, and on a nullable column, a button beside the input clears the color.

- `format(ColorFormat::Oklch)` writes the color in another notation than hex, such as `oklch(0.7686 0.1647 70.08)`, and the picker then edits that space's channels. `ColorFormat::Rgb` and `ColorFormat::Hsl` are the other two. The server requires a color in the field's notation, so a hex field refuses `orange`.
- `alpha()` adds a slider for transparency, which the text then includes.
- `swatches([..])` offers a palette, such as the brand's colors, each picked in one click.

A section of The Forge's website takes its accent from a few colors of the theme:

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

`Select`, `Radio`, `CheckboxList` and `ToggleButtons` choose among options, and the server refuses any value that isn't one of the field's options. An option whose value the column's type can't hold panics while the panel builds the form, so a mistyped option stops the boot.

On an enum column, `enum_options()` offers the enum's variants, provided the enum derives `halogen::HasLabel` and `halogen::HasOptions`. A variant reads as its `#[label("..")]`, as The Forge's `Amenity::Wifi` reads "Wi-Fi", or else as its name in sentence case, and the field writes the variant's serde name. Three more derives give the fields more to show of each variant:

- `halogen::HasColor`, a `halogen::Color` from `#[color(..)]`;
- `halogen::HasIcon`, a `halogen::Icon` from `#[icon(..)]`;
- `halogen::HasDescription`, a description from `#[description("..")]`.

The readers of a published post are one of three audiences:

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

`Visibility::options()` lists the variants with their labels, for `ToggleButtons::options`, a table column's `labels` or a filter's `options`. `Visibility::colors()`, `Visibility::icons()` and `Visibility::descriptions()` list the rest in the same order: colors and icons for toggle buttons, badges and icon columns, and descriptions for a radio, a checkbox list or a select. `HasColor` and `HasIcon` need a color and an icon on every variant, while `HasDescription` leaves a variant without `#[description]` undescribed. Built from these lists, a value looks the same on its form's buttons, in the table and on its View page, as a post's stage does. The builders take the lists rather than reading the enum's traits because Rust has no specialization that could tell an enum that derives them from one that doesn't.

All four choice fields take these options:

- `boolean()` offers "Yes" and "No" for a `bool` column.
- `disable_option_when(|value| ..)` shows the options for which the closure holds, matched by the text that each one submits, without letting the user pick them, and the server refuses them in a write.
- `multiple()`, on a list column, takes several options, from `min_items` to `max_items` of them. A `CheckboxList` takes `min_items` and `max_items` too, and once it holds its maximum, its other boxes can't be checked.
- In a list's items, a select's `disable_options_when_selected_in_sibling_repeater_items()` shows the options that another item chose without letting the user pick them, and refuses a write that chooses one option in two items (see [Lists and blocks](#lists-and-blocks)).
- A write that sends a multiple select, a checkbox list or a tags input more than 500 values is a `422` on the field before a single value is read. `max_items_for_processing` moves the cap, and `without_max_items_for_processing()` removes it.

Then each field shows its options in its own way:

- **`Select`** lists them in a dropdown, which `searchable()` narrows as the user types, and `option_groups` files them under headings. `descriptions([(value, "..")])` puts a line of text under an option's label, and `icons([(value, Icon::..)])` an icon before it, most often from an enum's `descriptions()` and `icons()`. Both follow the options, since a pair whose value isn't among them panics while the panel builds the form, naming the select. On a list column, `reorderable()` lets the user order the chosen options with buttons that move each one up or down, and the field writes them in that order; `reorderable` compiles on a list column only.
- **`Radio`** and **`CheckboxList`** explain each option underneath it with `descriptions`, and a radio's `inline()` sets its options in a row. Both lay their options out in `columns(2)`, or in `Breakpoints` whose count follows the screen's width, filled row by row, or down each column in turn with `grid_direction(GridDirection::Column)`, which keeps an alphabetical list reading downwards.
- A **`CheckboxList`** with `searchable()` gets a search box that narrows the options to those whose label contains what the user types, and with `bulk_toggleable()` a link that checks or unchecks them all.
- **`ToggleButtons`** shows the options as buttons with `icons` and `colors`, and `grouped()` joins the buttons into one control. `columns` and `grid_direction` lay them out as a radio's options are laid out, `full_width()` stretches them across the field, and `size(ActionSize::Large)` sizes them as action buttons, which are `ActionSize::Medium` unless set. `tooltips([..])` gives each button a tooltip, after which `hidden_button_labels()` shows only each button's icon, while its label still names it for screen readers. That needs an icon and a tooltip on every option, so `hidden_button_labels` compiles only after `tooltips`, and an option missing either panics while the panel builds the form.
- **`Toggle`** switches a `bool` on and off, with `on_icon`, `off_icon`, `on_color` and `off_color`. Its label sits beside the switch, and `inline(false)` moves it above, where other fields keep theirs.
- **`Checkbox`** checks a `bool`. `accepted()` requires it checked, as terms are, and `declined()` requires it unchecked; a `Toggle` takes both too.

A meetup's form picks its kind, its level, the languages it is held in, in order, and the audiences it invites, and a venue's amenities appear as icons that name themselves on hover:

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

These options decide what a select's list says, which side it opens on and what surrounds the select. A [relationship select](#relationships) takes them as well.

- `search_debounce(Duration::from_millis(500))` replaces the renderer's own pause: a searchable relationship select searches once the user has stopped typing for that long.
- `loading_message`, `searching_message`, `no_search_results_message`, `no_options_message` and `search_prompt` replace the panel's wording for that select: while its first options load, while a search runs, when a search finds nothing, when there are no options at all, and while the search box is empty.
- `without_selectable_placeholder()` keeps a select on a nullable column from going back to no choice once the user has made one: the list offers no empty option and the select has no clear button.
- The list opens below the select, or above it when there's no room below. `position(SelectPosition::Top)` or `SelectPosition::Bottom` pins it to one side, with `SelectPosition` from `halogen::schema`.
- `without_option_label_wrapping()` cuts a long option label short on one line rather than wrapping it.
- `prefix("..")`, `suffix("..")`, `prefix_icon(Icon::..)` and `suffix_icon(Icon::..)` put text or an icon on either side of the select, outside its value, as on a text input.

### Options that follow other fields

A select can take its options from the rest of the form. `options_from(Post::category_id, subcategories)` loads them from an async function of one other field's value, so that a post's subcategory follows its category. `options_from((Booking::venue_id, Booking::floor), rooms)` loads them from a function of a tuple of up to four fields' values, such as `|(venue, floor): (i64, i32)| async move { .. }`.

- The function runs on the server and may query the database.
- While a parent field is empty, the function isn't called and the select offers nothing.
- A moment after a parent's value changes, the page reloads the options and drops a choice that the reloaded options leave out.
- A write may choose only among the options that belong to the parent values it writes.
- In a list's items, the parents are fields of the same item, so each item's options follow that item's values.

The post's form below picks its stage and subcategory, who reads it and whether readers may comment:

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

`Select::relationship(Post::user_id, User::name)` picks a related record for a foreign key and labels each option with a text column of the related model. The column must hold the related model's key, or an `Option` of it, so a column of another type, such as `Post::title`, doesn't compile. In a resource's form, the panel boots only when one of the model's `#[belongs_to]` relations keeps its key in that column. An action's input and the items of a list have no relations, so there the select picks a record for any column of the key's type, and its options and labels come under the field's path in the items, as [Lists and blocks](#lists-and-blocks) describes.

The options come from the panel's resource of the related model, and the panel fails to boot without one. The select offers only the records in that resource's `query` scope, and only to a user whom its `view_any` allows, and a write that chooses any other record is an error on the field.

`Select::belongs_to_many(Post::tags, Tag::name)` and `CheckboxList::belongs_to_many(User::categories, Category::name)` choose several records of a `#[belongs_to_many]` relation, which the save syncs inside its transaction. The checkbox list shows the first 50 records by title, which its `searchable()` narrows in the browser, as an editor's beats are. The options of a relationship come from the server, so `descriptions` and `disable_option_when` on a relationship's checkbox list panic while the panel builds the form. These writes share the 500-value cap of the other list inputs, drop repeated keys, and check the added keys in one query.

These options narrow and label a relationship select's records:

- Its first options load when it opens, or with `preload()` as soon as it shows, which suits a magazine's handful of categories.
- Typing searches the related records on the server, by the title column or by the columns of `searchable_columns`.
- A search or a preload loads 50 records, or as many as `options_limit(n)` says. A static select already has all its options on the page, so the limit concerns relationships only.
- `modify_query` narrows the options, and so narrows what a write may choose.
- `option_label` labels each option from the whole record. `option_description(|user: &User| ..)` adds a line under the label and `option_image(User::avatar_url)` an image before it, such as a portrait, both from an `Option<String>`.
- `ignore_record()` leaves out the record being edited, for a relationship among the records of one model.

Read-only, a relationship select shows the related record's title. That's how a post's edit page shows its author, while its create page leaves the author to `Hidden::fill_on_create`. The post's reviewer shows with a portrait, and an editor who needs a tag the magazine has never used adds it from the post:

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

A relationship select can open the related resource's own form in a modal, so the user can add a record that doesn't exist yet, or correct the chosen one, without leaving the page. `create_option_form()` puts a button beside the select that opens the related resource's create form, and `edit_option_form()` a button that opens the chosen record's edit form. The Forge's meetup form does both for its venue, with `Select::relationship(Meetup::venue_id, Venue::name).create_option_form().edit_option_form()`, so a moderator scheduling a meetup books a venue, or fixes one's address, along the way.

- **The form belongs to the related resource.** The modal holds that resource's form as the user may see it, with its fields, rules and hooks, and its save runs that resource's write path, so its policy, validation, unique rules and [write events](resources.md#transactions-and-write-events) all apply.
- **The saved record becomes the choice.** It comes back as an option, labelled as the select labels its options, and the select takes it: a multiple select adds it, while a single select takes it as its value or relabels the record it already holds.
- **The related resource's policy decides who gets the buttons.** A user sees the create button when that policy allows them `view_any` and `create`, and the edit button when it allows them `view_any`, and loading or saving the edit form also checks `update` on the chosen record. Without the grant, the user sees no button, and a direct request gets a `403`.
- **The edit form carries only what the user may see.** It opens on the record whose key the select holds, within the related resource's query scope, and leaves out the values of fields that the user may not see, such as a venue's door code for an editor who books venues but doesn't open them. It brings the labels of the record's own relationship choices and the previews of its files, and its file fields upload for the related resource and its record, as that resource's edit page does.

The modal uses four routes: `GET` and `POST {panel}/{resource}/fields/{field}/option-form`, and `GET` and `PATCH {panel}/{resource}/fields/{field}/option-form/{key}`, where `key` is the chosen record's key as the select holds it, which the server looks up by the related resource's route key. A save answers with its errors in an error bag of their own, so that they never land on the page's fields, or flashes the saved option as `option`. In tests, `halogen::testing`'s `option_form`, `create_option`, `edit_option_form` and `update_option` send the modal's four requests as the browser does.

### Trees

`Select::tree(key, title, parent)` chooses a record of a model whose records nest under each other, such as a category under its parent, and shows the records as a tree for the user to expand:

- `key` is the foreign key that the field writes, `title` the related model's column that labels each record, and `parent` the related model's column holding the key of the record that each one sits under. `parent` must hold a key of the related model, or the field doesn't compile.
- The tree loads every record that the related resource lets the user see, up to a thousand, ordered by title under each parent. Only the branches leading to the chosen record start expanded, and `expanded()` opens them all.
- `modify_query(|query, user| ..)` narrows the records, as on a relationship select, and a nullable column gets a clear button.
- `ignore_record()`, in a tree over the form's own model, leaves out the record being edited along with every record under it, so a category can't sit under itself.

The browser leaves those records out, and the server refuses a write that chooses one however it was sent. The save walks up from the chosen parent through the parents of the related model's records, and a walk that reaches the record being edited is an error on the field. The save locks each record it reads until its transaction ends, and a resource with a tree always runs its updates in a transaction, so two saves that each move a category under the other can't close a loop between them.

The sections of The Forge nest in a tree:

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

A `DateTimePicker` on a `Timestamp` column edits an instant. It reads and shows the instant in the [panel's time zone](panel.md#time-zones), shows that zone's offset beside the input with the zone's name in the offset's tooltip, and stores the instant in UTC. `timezone("Asia/Ho_Chi_Minh")` gives one picker its own zone, by IANA name. A name that the zone database doesn't know panics while the panel builds the form, as does a second zone on the same picker.

A day or a wall time belongs to no zone:

- On a `civil::DateTime` column, the picker takes a wall time, a date and a time of day that no zone shifts, and on a `civil::Date` column a day.
- `DatePicker` picks a day too: it is a `DateTimePicker` with `without_time()`. A day picked for a `Timestamp` column is stored as midnight UTC on that day, so that it reads the same in every zone, and a day picked for a `civil::DateTime` column as its midnight.
- A `timezone` on a `civil::Date` or a `civil::DateTime` column panics while the panel builds the form.
- A `TimePicker` picks a time of day for a `civil::Time` column.

The picker is a date input with a button at its end that opens a calendar, and, unless it picks only a day, a time input beside it. The date input reads a date typed in the user's language, such as `3/4/2027` in American English, or an ISO date, once the user presses Enter or leaves the input. The time input takes its parts in turn, on the clock of the user's locale, and the arrow keys step the part that has the focus. A date picked without a time takes midnight until the user sets one. Below the `sm` breakpoint, the time and the zone's offset move under the date. `native()` swaps in the browser's own input, drawn and worded by the browser: it takes the bounds, but not the calendar's options nor the stepped list of times below, which the server still checks.

These options shape the calendar:

- `first_day_of_week(Weekday::Monday)` starts its weeks on that day instead of the day that the user's locale starts them on.
- `disabled_dates([civil::date(2026, 12, 25)])` strikes dates out of the calendar, and the server refuses them. An instant's date is read in the picker's zone, and each call adds dates.
- `default_focused_date(date)` opens an empty picker's calendar on that date instead of today, such as the day of the event that most entries belong to.
- `close_on_date_selection(false)` keeps the calendar open once the user picks a date. By default it closes, since the time has an input of its own.

`hours_step(2)`, `minutes_step(15)` and `seconds_step(30)` allow only the times whose hour, minute or second is a multiple of the step, counted in the picker's zone, and the server refuses any other with a message such as "The starts at field's minutes must be a multiple of 15." With an hours or a minutes step, the time input becomes a list of the times that the steps allow, in whole minutes, and the list also shows a stored time that falls off the steps until the user changes it. A seconds step keeps the time's parts and shows the seconds. An hours step runs from 1 to 23 and a minutes or a seconds step from 1 to 59, and any other value panics while the panel builds the form. `TimePicker` takes `minutes_step` as well, and lists its times between its `min_time` and `max_time`.

The pickers' bounds are enforced by the server's validation:

- `min_date` and `max_date` bound the days that the picker offers and that a save may hold: an instant's day in the picker's zone, a wall time's day as it stands, and for a picker without a time, the day picked.
- `after_date(Date::Now)` and `before_date(Date::Now)` require a moment after or before the one at which the server validates, and `Date::Today` a day after or before today in the picker's zone, which suits something still to come, such as a newsletter's send time. The server reads the time from Laravel for Rust's clock, so a test that travels in time moves it too.
- `after`, `after_or_equal`, `before` and `before_or_equal` compare the value with another date field's.
- A `TimePicker`'s `min_time` and `max_time` bound the time of day.

`DateTimePicker` and `TimePicker` show seconds unless the panel's [form defaults](#the-panels-form-defaults) leave them out. `without_seconds()` drops them from one picker and `seconds()` brings them back on one picker of a panel that drops them. A picker without seconds writes times without any. The Forge schedules posts, meetups, agenda slots and issues to the minute, so its panel drops the seconds from every picker with `FormDefaults::new().without_seconds()`.

### Ranges

`DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)` picks a range from a start to an end on one calendar: the user's first pick sets the first day and the second pick the last. Each end has its own input, labelled by its column, with a time beside it unless the range picks only dates, and the range's own label names both together. The range writes each column as a `DateTimePicker` would write it, and requires the end to fall on or after the start. A range is either whole or empty: it writes both ends, or, on two nullable columns, neither, and clearing one date clears both. A start that the model requires makes the range required. Both columns must hold the same kind of date, two instants, two wall times or two days, or the panel fails to boot.

Every option of the range, such as `timezone`, the calendar's options, the steps, `min_date`, `max_date` and `after_date`, applies to both ends. The range also takes what a field takes: a label, helper text, a place in the grid, `hidden_on` and conditions.

Every Forge meetup runs on Hanoi time, so its pickers stay in Hanoi's zone even for an organiser working from elsewhere, and its venues book rooms by the quarter hour. No post can be published before the day the magazine was founded:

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

Three fields handle files and formatted text. A `FileUpload` is a drop zone for a column that holds a file's path, or for a list column, such as `Json<Vec<String>>`, the paths of several files. A [`RichEditor`](#the-rich-editor) edits rich content as HTML or as TipTap's JSON, with custom blocks, mentions and merge tags, and a [`MarkdownEditor`](#the-markdown-editor) edits Markdown. Files reach the server in the same way for all three: the images that an editor attaches upload as a file field's files do, through the same routes and under the same protection.

### Uploads

A file upload works in a resource's form, in an [action's modal](actions.md#modals-and-input), on a [schema page](panel.md#schema-pages) such as the profile, and in the items of a repeater or the blocks of a builder over a JSON list. The user picks files, drops them on the zone or pastes them into it. Each file uploads on its own, with its progress, to `POST {panel}/uploads` as soon as it arrives. That request checks the file against the field's [rules](#the-rules-of-each-file), keeps it for a day on the panel's [files disk](panel.md#requests-and-writes), and answers with a token, which the form then submits in the file's place. A save waits until every upload has ended.

The token is encrypted with the application's key and bound to three things: the session, through its CSRF token; the target, what the field belongs to; and the field's path within that target, which is the field's name, such as `cover`, a path such as `speakers.headshot` inside a repeater's items, or `sections.sponsor.logo` inside a builder's sponsor blocks. Each target takes only the tokens uploaded for it:

| The field belongs to | Who may upload for it | What takes its token |
|---|---|---|
| A resource's create or edit form | A user whom the policy lets `create`, or `update` the record that the upload names | The form's save |
| The modal of a record action or a resource action | A user to whom the record offers the action, and whom the action's `authorize` admits, as for a run | The action's run |
| A schema page's form | A user who may open the page | The page's submit |
| The modal of a page's header action | A user who may open the page and run the action | The action's run |

The user must also see and be able to change the field itself, through its `visible_to` and `editable_by`, or the upload is a `403`, and a path that names no file field is a `404`. So a token uploaded for an action's modal never fills a field of the resource's form, even when both store the same files, and a token uploaded for a lenient field never fills a strict one: either is the field's `422`, "The selected slides is invalid." A token binds to its target and field but not to a record or an item, so a user who may run an action on two records can spend one upload on either, and the run authorizes that as it authorizes any other, while a token uploaded for a speaker's headshot fills the headshot of whichever speaker the form submits it for.

For a file field, the form may submit a token of its own, `null`, or a path that the record already holds in that field, in any of its items for a field of a list's items. Anything else, such as the path of another record's file, is a `422` under the field's path, such as `speakers.1.headshot`. A schema page keeps the paths that its `mount` gave the form, while an action's modal, which opens empty, takes fresh uploads only.

The save, the submit or the run copies each upload to the field's disk and directory, under a random name of its own that keeps the upload's extension. A save copies inside its transaction and, once that commits, deletes the uploads and every file it took off the record. An action's run keeps its copies once `handle` succeeds and deletes them if it fails, so the user can send the same uploads again. An upload that nothing takes within a day stays on the files disk until [`halogen:prune`](deployment.md#uploads-and-files) deletes it. Deleting a record leaves its files where they are.

Each user uploads at most 60 files a minute, and a `429` answers past that. `Panel::max_pending_upload_bytes` caps how many bytes of a user's uploads may wait for a save at once, and refuses an upload beyond it with a `422` (see [Security](security.md#file-uploads-and-rich-editor-attachments)). An upload request stays under the server's limit of 16 MB, unless `LimitUploads` raises it.

Some places take no uploads. A file field in a bulk action, in an action of the user menu or in an item of a `Repeater::has_many`, whose items are records of their own, keeps the panel from booting. A relation manager's forms and actions take no uploads either, and show their file fields locked.

### Images

`image()` accepts only JPEG, PNG, GIF, BMP and WebP images, which the server recognizes by their content, and refuses an SVG, which can carry scripts. The field previews each image. The browser can also prepare a JPEG, PNG or WebP image before it uploads, through these options, each of which implies `image()`:

| Option | What the browser does |
|---|---|
| `image_editor()` | Opens each image that the user picks in an editor, where they crop, rotate and flip it, then save it to upload it. Cancelling the editor leaves that image out. The crop keeps the field's `image_aspect_ratio`, or else is free, and never shrinks below the minimum width and height of its `image_dimensions`. |
| `image_editor_aspect_ratios([AspectRatio::new(16, 9), AspectRatio::SQUARE])` | Offers these shapes in the editor, which opens on the first. |
| `circle_cropper()` | Has the user pan and zoom the image under a round frame, and keeps a square image whose corners are transparent, as a PNG. |
| `automatically_crop_to(AspectRatio::new(16, 9))` | Crops each image to that shape about its middle, unless the user cropped it in the editor. |
| `automatically_resize_to_width(1600)` | Scales an image wider than 1,600 pixels down to that width. |
| `avatar()` | A round portrait, such as a person's photo: one square image, cropped about its middle, scaled to 500 pixels and shown in a circle. |

A field that prepares images, or that checks their `image_dimensions` or `image_aspect_ratio`, also has the browser turn each image upright by its EXIF orientation. The server reads an image's width and height from its header, so it then checks the image as the user sees it. A GIF or a BMP, which the browser doesn't write, uploads untouched. The editor comes in a chunk of its own the first time it opens, and while the user crops an image, the image's row reads "Cropping" and its name.

Staff choose their own portrait on the profile, a [schema page](panel.md#schema-pages), whose `avatar()` field crops it square, then round in the editor: `FileUpload::new(Profile::avatar).avatar().circle_cropper().disk("public").directory("avatars")`.

### The rules of each file

These options validate each file. The upload request checks them first, and the save, the submit or the run checks the waiting file's size and image shape again, in case the rules changed after it uploaded, with the error in the field's own words, such as "The cover field must be at least 640 pixels wide.":

| Option | Takes |
|---|---|
| `accepted_file_types(["image/jpeg", "image/png"])` | Files of these MIME types, such as `application/pdf` or `image/*`, or extensions, such as `pdf`, checked by the file's content |
| `min_size_kb(10)`, `max_size_kb(2_048)` | Files of at least or at most this many kilobytes of 1,024 bytes. An upload request also stays under the server's limit, 16 MB unless `LimitUploads` raises it. |
| `image_dimensions(ImageDimensions::new().min_width(640).max_height(4_000))` | Images within these bounds, in pixels: `min_width`, `max_width`, `min_height` and `max_height` |
| `image_aspect_ratio(AspectRatio::new(16, 9))` | Images of this shape, within a pixel of rounding |
| `min_files(2)`, `max_files(10)`, on a list | At least or at most this many files. The drop zone takes no more once it holds the maximum. |

The drop zone turns away a file of the wrong type or size before it uploads, so the user learns at once, while the server's check remains the one that counts.

A post's cover is licensed, so it stays private, and it must fit the website's 16:9 slot at 640 pixels wide or more:

```rust
# use app::*;
use halogen::form::{AspectRatio, Checkbox, FileUpload, Form, ImageDimensions, TextInput, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            // The magazine licenses its covers, so they stay private, and their previews are signed.
            FileUpload::new(Post::cover)
                .image()
                .disk("local")
                .directory("covers")
                .accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                .max_size_kb(2_048)
                .image_aspect_ratio(AspectRatio::new(16, 9))
                .image_dimensions(ImageDimensions::new().min_width(640)),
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

### Showing and keeping files

The edit and View pages show each stored file with its preview, a thumbnail for an image and the name for any other file. On a private disk, the previews go through signed URLs that last 30 minutes. The disk named `public` is public and every other disk private, unless `visibility(FileVisibility::Public)` or `FileVisibility::Private` says otherwise. These options shape what the field shows and what the user may do with the files:

| Option | Effect |
|---|---|
| `downloadable()`, `openable()` | A link that downloads each stored file, or opens it in a new tab. A private file's link is signed, and shows only to a user whom the policy lets `view` the record. |
| `without_previews()` | Shows the files by name, without an image's thumbnail. |
| `without_deleting()` | Keeps the user from removing a chosen file: they replace it, or add others. |
| `without_pasting()` | Ignores a file pasted into the drop zone. |
| `panel_layout(PanelLayout::Grid)` | Lays the files out as large thumbnails side by side, for photos, rather than as a list. |
| `reorderable()`, on a list | Lets the user put the files in order, which the column keeps: by dragging a file's handle, or with its keys, as [Ordering items](#ordering-items) describes. `reorderable_with_buttons()` adds buttons that move a file up and down. |
| `append_files()`, on a list | Adds the files that the user picks at the end of the list rather than at its start. |
| `max_parallel_uploads(2)` | Uploads at most two of the files picked together at a time, and the rest as those end. |

Every stored file gets a random name, so the names that users give their files never collide. `store_file_names_in(Meetup::slide_names)` keeps the names that the files had on the user's computer in another field of the same form, such as a `Hidden` one: a list's names, by path, in a `Json<BTreeMap<String, String>>`, or one file's name in an `Option<String>`. The save writes that field from the uploads it takes, whatever the input holds for it, and the file field shows and downloads each file under its name. Names for one file on a list field, or names for a list on a single-file field, keep the panel from booting. `file_name_using(|name| ..)` instead stores each file under the name that the closure makes of its original name, inside a random directory of its own, so two files of one name never meet. The closure receives the original name's last segment, and only the last segment of what it returns counts.

The speakers' decks of a meetup keep the names their speakers gave them and download from the website, and a venue's photos sit in a grid, where the organiser orders them and the first leads on the website:

```rust
# use app::*;
use halogen::form::{FileUpload, Form, Hidden, PanelLayout, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Meetup, MeetupPolicy, Venue, VenuePolicy};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            // The website offers each deck under the name its speaker gave it.
            FileUpload::new(Meetup::slides)
                .disk("public")
                .directory("slides")
                .accepted_file_types(["application/pdf"])
                .max_size_kb(20_480)
                .store_file_names_in(Meetup::slide_names)
                .downloadable()
                .helper_text("The speakers' decks, after the meetup."),
            Hidden::new(Meetup::slide_names),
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
            // The first photo leads on the website, and the ones added later join the end.
            FileUpload::new(Venue::photos)
                .image()
                .disk("public")
                .directory("venues")
                .reorderable()
                .max_files(10)
                .panel_layout(PanelLayout::Grid)
                .append_files()
                .column_span_full(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name).sortable().searchable(),))
    }
}
# fn main() {}
```

Later decks reach a meetup through the modal of an action, whose field uploads for that action alone, as [Actions](actions.md#modals-and-input) shows.

### The rich editor

A `RichEditor` is a TipTap editor. It writes HTML to a text column, or TipTap's JSON document to a `Json<Value>` column, and an empty editor writes `null`, or an empty string to a text column that doesn't take `null`. The page loads the editor in a chunk of its own the first time a form shows one. The editor is at least `10rem` high, or as high as `min_height("20rem")` says, and `max_height("40rem")` makes its content scroll past that height. Below the `md` breakpoint, it writes at 16 pixels, so that a phone doesn't zoom in on it.

**Sanitizing.** Whatever the browser sends, the server sanitizes the content of every save against an allow-list of what the editor itself writes: its marks and blocks, its tables, grids and collapsible sections, their alignments and column widths, the text colors that it offers, and links whose URL scheme is `http`, `https`, `mailto`, `tel` or one of the field's `link_protocols`. A `<script>`, an `onerror` attribute or a `javascript:` link never reaches the database, and the nodes of a JSON document nest at most 100 deep. The allow-list widens only by what the field declares: the elements of its [plugins](#plugins), and its [custom blocks, mentions and merge tags](#custom-blocks). The Markdown of a field's [hint, helper text and slots](#hints-helper-text-and-slots) passes through the same allow-list, and so does [`rich_content::render`](#rendering-rich-content).

**Images.** The `AttachFiles` tool uploads images as a `FileUpload` uploads its files, for the editor's field, through the same [routes and tokens](#uploads). Unless the `file_attachments_*` options say otherwise, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB and stores them at the root of the default disk:

- `file_attachments_disk("local")` and `file_attachments_directory("posts")` decide where the images are stored;
- `file_attachments_accepted_file_types([..])` and `file_attachments_max_size_kb(4_096)` limit what the editor takes, and the server checks each file's content against them;
- `file_attachments_visibility(FileVisibility::Public)` keeps each image's public URL in the content, which the disk named `public` does by default, while a private image shows through a signed URL that lasts 30 minutes;
- `resizable_images()` lets the user resize an image by its handles, and stores its width and height.

The content keeps each image's path in its `data-id`. A save refuses with a `422` an ID that is neither a token that the session uploaded for the field nor an image that the record already holds. It stores each upload on the disk inside its transaction and, once that commits, deletes the images that it removed from the content.

A meetup's blurb is TipTap's JSON, and since the website shows its images, they keep their public URLs:

```rust
# use app::*;
use halogen::form::{FileVisibility, Form, RichEditor, RichEditorTool, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Meetup, MeetupPolicy};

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
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}
# fn main() {}
```

### The toolbar

`toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])` lays the toolbar out in groups of buttons, and `disable_toolbar_buttons(&[..])` removes buttons from it. An editor that sets neither shows Bold, Italic, Underline, Strike, Subscript, Superscript and Link; H2 and H3; the three alignments; Blockquote, CodeBlock, BulletList and OrderedList; AttachFiles; and Undo and Redo. While the user works in the editor, the toolbar stays at the top of the view, unless `without_sticky_toolbar()` lets it scroll away with the content, and the buttons that don't fit its width move into a menu at its end.

| `RichEditorTool` | What it does |
|---|---|
| `Bold`, `Italic`, `Underline`, `Strike`, `Subscript`, `Superscript`, `Code`, `Highlight`, `Small` | Formats the selected text: `Code` as inline code, `Highlight` in a `<mark>`, and `Small` as small print |
| `Link` | Links the selected text |
| `TextColor` | Colors the selected text with one of the editor's [text colors](#text-colors) |
| `Paragraph`, `Lead`, `H1` to `H6` | Turns the block into a paragraph, the lead paragraph that opens an article, or a heading |
| `AlignStart`, `AlignCenter`, `AlignEnd`, `AlignJustify` | Aligns the block's text |
| `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `HorizontalRule` | Inserts a quotation, a block of code, a list or a rule |
| `Details` | Inserts a collapsible section with its summary |
| `Table`, then `TableAddColumnBefore`, `TableAddColumnAfter`, `TableDeleteColumn`, `TableAddRowBefore`, `TableAddRowAfter`, `TableDeleteRow`, `TableMergeCells`, `TableSplitCell`, `TableToggleHeaderRow`, `TableToggleHeaderCell`, `TableDelete` | Inserts a table of three columns and two rows under a header row, then edits the table that the cursor is in |
| `Grid`, then `GridAddColumnBefore`, `GridAddColumnAfter`, `GridDeleteColumn`, `GridDelete` | Inserts a grid of two columns, of up to 12, then edits it. Deleting a grid keeps its content. |
| `AttachFiles` | Attaches images, which upload before the save |
| `CustomBlocks` | Opens a menu of the editor's [custom blocks](#custom-blocks) |
| `MergeTags` | Opens a menu of the editor's [merge tags](#mentions-and-merge-tags) |
| `ClearFormatting`, `Undo`, `Redo` | Clears the selection's formatting, and undoes or redoes a change |

A `ToolbarButtonGroup` gathers several tools in a dropdown, as in `ToolbarButtonGroup::new("Heading", [RichEditorTool::H2, RichEditorTool::H3])`. Its trigger shows the icon of whichever of its tools is on where the cursor is, or else its first tool's, unless `icon(Icon::Heading2)` fixes one, and `textual_buttons()` lists its tools by label beside their icons. A dropdown takes its place among the tools as a `ToolbarItem`, so a toolbar that holds one names its items' type: `toolbar_buttons::<ToolbarItem>(&[&[RichEditorTool::Bold.into(), group.into()]])`. `disable_toolbar_buttons` removes tools from the dropdowns as well, and drops a dropdown that it leaves empty.

`floating_toolbars([(RichEditorNode::Table, &[RichEditorTool::TableAddRowAfter][..])])` shows tools beside the cursor while it is inside a node of a kind: a `Paragraph`, a `Heading`, a `Lead`, a `Blockquote`, a `CodeBlock`, a `BulletList`, an `OrderedList`, an `Image`, `Details`, a `Table` or a `Grid`. Where nodes nest, such as a table inside a grid, the innermost node's toolbar shows.

`link_protocols(["ftp"])` lets links take more URL schemes than `http`, `https`, `mailto` and `tel`. A scheme that runs script or embeds content, `javascript`, `vbscript`, `data`, `blob` or `file`, panics while the panel builds the form, and so does text that isn't a scheme.

A post is written with a toolbar of the magazine's own: its headings sit in a dropdown, and its tables and grids show their tools beside the cursor. The images belong to the magazine, so they stay on the private `local` disk:

```rust
# use app::*;
use halogen::form::{
    Form, RichEditor, RichEditorNode, RichEditorTool as Tool, TextInput, ToolbarButtonGroup, ToolbarItem,
};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            // The title is the page's `h1`, so the content's headings start at `h2`.
            TextInput::new(Post::title).required().max_length(255),
            RichEditor::new(Post::content)
                .toolbar_buttons::<ToolbarItem>(&[
                    &[
                        Tool::Bold.into(),
                        Tool::Italic.into(),
                        Tool::Strike.into(),
                        Tool::Code.into(),
                        Tool::Highlight.into(),
                        Tool::Small.into(),
                        Tool::Link.into(),
                    ],
                    &[
                        ToolbarButtonGroup::new("Heading", [Tool::H2, Tool::H3, Tool::H4])
                            .textual_buttons()
                            .into(),
                        Tool::Lead.into(),
                    ],
                    &[
                        Tool::Blockquote.into(),
                        Tool::CodeBlock.into(),
                        Tool::BulletList.into(),
                        Tool::OrderedList.into(),
                    ],
                    &[Tool::Table.into(), Tool::Grid.into(), Tool::Details.into(), Tool::AttachFiles.into()],
                    &[Tool::Undo.into(), Tool::Redo.into()],
                ])
                .floating_toolbars([
                    (
                        RichEditorNode::Table,
                        &[
                            Tool::TableAddColumnAfter,
                            Tool::TableDeleteColumn,
                            Tool::TableAddRowAfter,
                            Tool::TableDeleteRow,
                            Tool::TableToggleHeaderRow,
                            Tool::TableDelete,
                        ][..],
                    ),
                    (
                        RichEditorNode::Grid,
                        &[Tool::GridAddColumnAfter, Tool::GridDeleteColumn, Tool::GridDelete][..],
                    ),
                ])
                .min_height("20rem")
                .resizable_images()
                .file_attachments_disk("local")
                .file_attachments_directory("posts")
                .file_attachments_accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                .file_attachments_max_size_kb(4_096)
                .column_span_full(),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

#### Text colors

By default, the `TextColor` tool offers Tailwind's red, orange, amber, green, teal, blue, violet and pink, at their 600 shades in light mode and their 400 shades in dark mode, named in the user's language. `text_colors([TextColor::new("brand", "Brand", "#0369a1").dark("#7dd3fc")])` offers other colors instead. Each has the key that the content stores, its label and its CSS color, and `dark` gives it another color for dark mode. The content keeps only the keys that the editor offers, so a color's CSS can change without touching the text that uses it. A key with anything but ASCII letters, digits, `-` and `_`, or a color that isn't valid CSS, panics while the panel builds the form. An editor whose toolbar lacks the tool keeps no color at all.

### Custom blocks

A custom block is content that the application draws. The user inserts it through a form, the content stores the form's values, and the server previews the block in the editor and [renders](#rendering-rich-content) it on the application's pages. The block is a struct that derives `halogen::Input`, `Serialize` and `Deserialize`, whose fields the block's form binds to, and that implements `halogen::rich_content::CustomBlock`:

| Item | What it gives |
|---|---|
| `const ID` | The block's type, which the content stores, unique among an editor's blocks |
| `const LABEL` | What the custom blocks tool and the block's modal call it |
| `fn icon()` | The icon beside its label in the tool, none unless it returns one |
| `async fn form(form)` | The form that the user fills as they insert or edit the block |
| `async fn render(&self)` | The block's HTML, which the application trusts, so a view or the code that writes it escapes what the block holds |
| `async fn preview(&self)` | What the editor shows of the block: its `render` unless it returns other HTML |

The form is built for each request, so its options may come from the database. It takes only a form's own fields: a field that is `unique`, uploads files, chooses a relationship, or carries `visible_to` or `editable_by` makes the form's request a server error that names the field.

`custom_block::<MeetupCard>()` declares a block on an editor whose toolbar holds `RichEditorTool::CustomBlocks`. That tool lists the editor's blocks, and the one the user picks opens its form in a modal. On insert, the browser sends the form's values to the server, which validates them by the form's rules, shows any errors under their fields, and answers with the block's config and its preview. The content stores the block as `<div data-type="customBlock" data-id="meetup-card" data-config="{..}">`, or as a `customBlock` node in a JSON document, and the editor shows the preview in a frame that names the block, from which the user edits or removes it. A block that the content already holds shows its preview too, fetched once for each config from the config as a save keeps it, without the form's rules. Those rules check a block as the user inserts it, so a card whose meetup has since started keeps its preview.

A save keeps a block only when the editor declares its type and its config decodes into the block's struct, which then writes the config again. Any other block is dropped with whatever it holds, whether a request slipped it past the editor or the editor has stopped declaring its type.

Each block has three routes:

- `GET {panel}/{resource}/fields/{field}/blocks/{block}` answers the modal's heading and the block's form.
- `POST` to the same URL, with the form's values, answers the config and the preview, or a `422` with the errors by field.
- `POST {panel}/{resource}/fields/{field}/blocks/{block}/preview`, with a stored config, answers the config and the preview of a block that the content holds, or a `422` when the config doesn't decode into the block's struct.

Each route requires that the user see the field and that the resource's policy allow them `view_any` or `create`, and a block that the editor doesn't declare is a `404`. These routes, like those of the mentions below, serve a resource's create and edit forms, so an editor in an action's modal or on a schema page offers neither custom blocks nor mentions.

Writers invite readers to coming meetups with a card, which the website draws from the meetup as it stands, and ask a colleague to read a passage by mentioning them:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Form, RichEditor, RichEditorTool, Select, TextInput};
use halogen::rich_content::{CustomBlock, Mentions};
use halogen::table::{Table, TextColumn};
use laravel::time::Timestamp;
use laravel::view::{Html, data, view};
use serde::{Deserialize, Serialize};

use crate::models::{Meetup, Post, PostPolicy, User};

/// A card that invites a post's readers to a meetup to come.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct MeetupCard {
    pub meetup_id: i64,
}

impl CustomBlock for MeetupCard {
    const ID: &'static str = "meetup-card";
    const LABEL: &'static str = "Meetup card";

    fn icon() -> Option<Icon> {
        Some(Icon::CalendarDays)
    }

    async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
        let upcoming = Meetup::query()
            .filter(Meetup::starts_at.ge(Timestamp::now()))
            .order_by(Meetup::starts_at.asc())
            .get()
            .await?;
        Ok(form.components((Select::new(MeetupCard::meetup_id)
            .label("Meetup")
            .options(upcoming.into_iter().map(|meetup| (meetup.id, meetup.title)))
            .required(),)))
    }

    /// Nothing once the meetup is deleted.
    async fn render(&self) -> laravel::Result<Html> {
        let Some(meetup) = Meetup::find(self.meetup_id).await? else {
            return Ok(Html::default());
        };
        view(
            "blocks.meetup-card",
            data! { title => meetup.title, starts_at => meetup.starts_at.to_string() },
        )
        .render()
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            RichEditor::new(Post::content)
                .toolbar_buttons(&[
                    &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                    &[RichEditorTool::H2, RichEditorTool::H3],
                    &[RichEditorTool::AttachFiles, RichEditorTool::CustomBlocks],
                    &[RichEditorTool::Undo, RichEditorTool::Redo],
                ])
                .custom_block::<MeetupCard>()
                .mentions(Mentions::new(User::name).searchable_columns([User::name, User::email]))
                .column_span_full(),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

### Mentions and merge tags

`mentions(Mentions::new(User::name))` lets the user mention a record by typing `@`. As they type, the editor asks the server for up to 50 records whose title column, or one of the columns of `searchable_columns([User::name, User::email])`, contains the text, and `modify_query(|query, user: &User| ..)` narrows the records further. The records come from the panel's resource of the mentioned model, within its query scope, and only for a user whom its policy allows `view_any`. The search is a background request to `GET {panel}/{resource}/fields/{field}/mentions?search=..`, which answers the records' keys and labels, or a `403` when the user may not list the mentioned records or the panel has no resource for their model. The content stores a mention as TipTap's `<span data-type="mention" data-id="{key}" data-label="{label}">`, with the record's label at that moment, and shows it as `@` followed by the label.

`merge_tags(SubscriberTag::options())` lets the user insert placeholders that the application fills in when it renders the content, such as a reader's first name in a newsletter. The user types `{{` or picks a tag from the `RichEditorTool::MergeTags` tool, and the editor shows the tag as `{{ First name }}`. Tags are values of a type whose serde form is the tag's name, each with its label, as an enum that derives `halogen::HasLabel` and `halogen::HasOptions` lists them with `options()`. A tag that doesn't serialize as a string panics while the panel builds the form. The content stores a tag by its name, as `<span data-type="mergeTag" data-id="first_name">`, or as a `mergeTag` node.

A save keeps mentions only in an editor that declares them, and only the merge tags that its editor declares. Any other mention or merge tag turns into the plain text that it showed, so a tag that the application doesn't fill, such as one that a request makes up, never reaches a reader as a placeholder. The newsletter's editor's note greets each reader, as the [wizard](#wizards) below declares it, and [Rendering rich content](#rendering-rich-content) fills in its tags for each one.

### Plugins

A plugin brings TipTap extensions to an editor, for a node or a mark that the editor doesn't write itself, such as a callout. It implements `halogen::form::RichEditorPlugin`:

- `NAME`, the name that the extensions are registered under;
- `ELEMENTS`, the HTML elements that the extensions write, each with the attributes it keeps, where a URL attribute such as `href` keeps only the URLs that the editor's links take;
- `NODES` and `MARKS`, the JSON nodes and marks that they write, each with its attributes, whose values are strings, numbers or booleans.

`plugin::<Callouts>()` adds the plugin to an editor, whose sanitizer then keeps what the plugin declares, and `rich_content::render(..).plugin::<Callouts>()` keeps the same when a page renders the content. The application's asset module registers the extensions with `registerHalogenEditorExtensions("callouts", () => import('./callouts'))` from `@halogenhq/core/registry`. The module's default export is the list of extensions, which import `@tiptap/core` as the panel's import map shares it, so they run on the editor's own copy.

### Rendering rich content

`halogen::rich_content::render(&post.content)` turns stored content into the HTML that a page of the application shows, such as the website's article, an email or a preview. It takes the content as its column holds it, HTML in a `String` or TipTap's JSON document in a `Json<Value>`, or an `Option` of either, and `to_html().await?` returns a `laravel::view::Html`, which a view takes with `with_html`. A document renders as the HTML that the editor writes for it, and the content is first sanitized with the editor's allow-list, whatever wrote it:

- `custom_block::<MeetupCard>()` draws each block of that type with its `render`, and drops a block of any type that the renderer doesn't declare, along with whatever it holds.
- `merge_tags(|tag: SubscriberTag| ..)` replaces each merge tag with the text that the closure returns for it, escaped in the HTML. A tag that doesn't decode into the closure's type, and every tag without `merge_tags`, shows as `{{ name }}`.
- A mention renders as the editor displays it: `@` and its label.
- `file_attachments_disk("local")` gives each image that holds a path but no URL, as a private disk's images do, a URL on that disk, signed for 30 minutes unless `file_attachments_visibility` makes it public.
- `text_colors`, `link_protocols` and `plugin` keep, beside the editor's own output, what the editor that wrote the content keeps.

The website renders a post as its editor shows it, meetup cards and private images included, and the newsletter greets each reader in the editor's note:

```rust
# use app::*;
use halogen::rich_content;
use laravel::view::Html;

use crate::admin::blocks::MeetupCard;
use crate::models::{Issue, Post, Subscriber, SubscriberTag};

/// The post's content as the website shows it.
async fn article(post: &Post) -> laravel::Result<Html> {
    rich_content::render(&post.content)
        .custom_block::<MeetupCard>()
        .file_attachments_disk("local")
        .to_html()
        .await
}

/// The issue's editor's note, greeting `reader`.
async fn note(issue: &Issue, reader: &Subscriber) -> laravel::Result<Html> {
    rich_content::render(&issue.intro)
        .merge_tags(|tag: SubscriberTag| reader.merge_tag(tag))
        .to_html()
        .await
}
# fn main() {}
```

### The Markdown editor

A `MarkdownEditor` is a textarea with a toolbar that inserts Markdown, beside a preview. It stores the Markdown exactly as the user wrote it, raw HTML included. The preview renders it with marked and sanitizes the HTML with DOMPurify, and your application should sanitize it too, wherever it renders it. The editor is at least `10rem` high, or as high as `min_height` says, and `max_height` makes the text scroll past a height.

`toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::Italic], &[MarkdownEditorTool::Link]])` lays the toolbar out in groups, and `disable_toolbar_buttons` removes buttons from it. The tools are `Bold`, `Italic`, `Strike`, `Link`, `Heading`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Table`, `AttachFiles`, `Undo` and `Redo`, and an editor that sets no toolbar shows all of them but `AttachFiles`.

With `AttachFiles` in its toolbar, the editor lets the user attach images, which upload as a `FileUpload`'s files do, through the same [routes and tokens](#uploads), under the same protection:

- The editor inserts each image as `![name](token)`, and the preview shows it from the file.
- The save stores the file on the attachments' disk and writes its URL where the token was. Markdown keeps its images' URLs, so the disk serves public ones: the `public` disk at its root, unless `file_attachments_disk` and `file_attachments_directory` say otherwise.
- An image whose URL lies on that disk must be one that the record already holds, so a token that the session didn't upload for the field, or another record's image, is a `422`. An image from anywhere else stays as written.
- Once the save commits, the images taken out of the text leave the disk.

Unless `file_attachments_accepted_file_types` and `file_attachments_max_size_kb` say otherwise, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. Without the tool, the editor uploads nothing, and its images are text like the rest.

Readers write their comments in Markdown, with code blocks and screenshots of what they ran into, which the website shows from the public disk:

```rust
# use app::*;
use halogen::form::{Form, MarkdownEditor, MarkdownEditorTool, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Comment, CommentPolicy, Post};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        use MarkdownEditorTool::*;

        form.components((
            Select::relationship(Comment::post_id, Post::title)
                .label("Post")
                .searchable()
                .required(),
            TextInput::new(Comment::author_name).required().max_length(255),
            MarkdownEditor::new(Comment::body)
                .required()
                .max_length(10_000)
                .toolbar_buttons(&[
                    &[Bold, Italic, Link],
                    &[Blockquote, CodeBlock, BulletList, OrderedList],
                    &[AttachFiles],
                    &[Undo, Redo],
                ])
                .file_attachments_directory("comments")
                .max_height("32rem"),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table.columns((TextColumn::new(Comment::author_name).searchable(),))
    }
}
# fn main() {}
```

## Sliders and code

A `Slider` picks a number by moving a thumb along a track from `min_value` to `max_value`, which are 0 and 100 unless set. It binds to a number column, an integer, a float or a `Decimal`, or an `Option` of one, and its bounds are written in the column's own number type, as a `TextInput`'s are: `Slider::new(column).max_value(50).step(5)`. The server refuses a value out of bounds, while `step` only sets how far each move carries the thumb, counted from the lowest value. The value shows beside the label. The arrow keys move the thumb one step, Page Up and Page Down ten steps, and Home and End to the bounds.

On a `Json<[T; 2]>` column of a number type, the slider picks a range. It has a thumb for the low end and one for the high end, which screen readers announce as the field's low and high ends, and it writes the pair as a JSON array. The server refuses a pair with an end out of bounds, and one whose low end is above its high end. On a nullable column, an empty value shows the thumbs at the bounds until the user moves one.

A `CodeEditor` edits code in CodeMirror, a monospaced editor with numbered lines, which the page loads in a chunk of its own the first time a form shows one. It binds to a `String` column, where it writes the code exactly as typed, to a `Json<Value>` column, or to an `Option` of either. `language(Language::Json)` highlights JSON and has the server refuse text that isn't JSON. On a `Json<Value>` column, the editor shows the column's JSON as indented text, the server refuses text that isn't JSON whatever the language, and the form writes the JSON that the text holds. On a nullable column, an empty editor writes `null`, and `default("..")` sets the code that the create page starts with.

The publisher's JSON-LD, which the website embeds in every page, is text on the Settings page, edited as JSON:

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

A `Repeater` edits a list of items, and the user fills in each item through a small form of its own. The repeater binds to a `Json<Vec<T>>` column of a struct that derives `halogen::Input`, and the fields of the item form bind to the struct's typed keys, such as `Speaker::name`. The server validates each item by the rules of its form, with the item's own values in its conditions, and reports an item's errors under its path, such as `speakers.0.name`, so the page marks the field of the right item.

An item's fields are fields like any other, and each one names itself by its path in the form, such as `speakers.headshot`:

- **Files.** A file field uploads for that path, and its token fills that field in any item of the list and nowhere else (see [Uploads](#uploads)).
- **Related records.** A [relationship select](#relationships) offers the records of the related model's resource, from `{panel}/{resource}/fields/speakers.team_id/options`, to a user whom that resource lets `view_any`, and a write that chooses another record is an error on the item's field. The edit page labels the records that the items chose under the same path.
- **Options of the item's other fields.** A select's [`options_from`](#options-that-follow-other-fields) reads the values of its own item, so each item's options follow that item's parent field.
- **Who sees and changes it.** `visible_to` and `editable_by` hold for the field in every item, and an upload for a field that the user may not change is a `403`.
- **Values that differ between items.** `distinct()` requires a value that no other item holds, such as a speaker's GitHub account. The error marks the later of two items alike, and a blank value doesn't count. On a `Toggle` or a `Checkbox`, one item at most may be on, and on a multiple choice, each option may be chosen in one item at most. A select's `disable_options_when_selected_in_sibling_repeater_items()` shows the options that another item chose without letting the user pick them, and is `distinct()` as well.

A few fields need the form's own state or its own record, and the panel fails to boot on one of them in an item form: a field that is `unique` or [live](#live-fields), a select with `create_option_form` or `edit_option_form`, a has-many repeater, a [form action](actions.md#form-actions), and item conditions that read one another in a cycle.

`Repeater::has_many(Meetup::agenda_items)` edits the records of a `#[has_many]` relation instead of a JSON column. The save writes them once the record is written, inside the same transaction, through the related model's setters:

- an item that carries a record's key updates that record;
- an item without a key creates one;
- a record that no item names is deleted, unless the repeater has `without_deleting()`.

The policy of the related model's resource authorizes each of these writes, and a denial rolls back the whole save, the records written before it included. `order_column` keeps the items' order in an integer column, and without it the items of a has-many repeater keep the order of their keys and don't move. The items are records of their own, so a field that uploads files, a rich editor's attachments included, keeps the panel from booting there. A has-many repeater suits a few records that mean something only with their owner. Many records, or records with a table and actions of their own, belong in a [relation manager](resources.md#relation-managers).

A meetup's guest speakers have no account, each one with a headshot and a GitHub account of their own, numbered in the order they take the stage, and its agenda is a list of records, which reads as a running order with a row per slot:

```rust
# use app::*;
use halogen::action::ClientAction;
use halogen::form::{FileUpload, FileVisibility, Form, Repeater, TableColumn, TextInput, TimePicker, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{AgendaItem, Meetup, MeetupPolicy, Speaker};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            // A guest speaker has no account, and a keynote speaker leaves an email, which the
            // organisers copy to write to them about the night.
            Repeater::new(Meetup::speakers)
                .schema(|speaker: Form<Speaker>| {
                    speaker.columns(2).components((
                        TextInput::new(Speaker::name).required().max_length(100),
                        TextInput::new(Speaker::topic).required().max_length(255),
                        TextInput::new(Speaker::minutes).required().min_value(5).max_value(120),
                        TextInput::new(Speaker::github)
                            .label("GitHub")
                            .validation_attribute("GitHub account")
                            .alpha_dash()
                            .max_length(39)
                            .prefix("github.com/")
                            .distinct(),
                        Toggle::new(Speaker::keynote),
                        TextInput::new(Speaker::email).email().required_if_accepted(Speaker::keynote),
                        FileUpload::new(Speaker::headshot)
                            .avatar()
                            .disk("public")
                            .directory("speakers")
                            .visibility(FileVisibility::Public)
                            .max_size_kb(1024),
                    ))
                })
                .item_label(Speaker::name)
                .item_numbers()
                .extra_item_actions([ClientAction::copy("Copy email", Speaker::email)])
                .add_action_label("Add speaker")
                .max_items(8)
                .cloneable()
                .collapsible(),
            // Each slot of the agenda is a record, which the meetup's save writes in order, and
            // starts on a five-minute mark of the printed programme.
            Repeater::has_many(Meetup::agenda_items)
                .schema(|slot: Form<AgendaItem>| {
                    slot.components((
                        TextInput::new(AgendaItem::title).required().max_length(255),
                        TimePicker::new(AgendaItem::starts_at).required().minutes_step(5),
                        TextInput::new(AgendaItem::minutes).min_value(5).max_value(240),
                    ))
                })
                .table([
                    TableColumn::new("Title").mark_as_required(),
                    TableColumn::new("Starts at").mark_as_required().width("10rem"),
                    TableColumn::new("Minutes").width("8rem"),
                ])
                .compact()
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

A repeater or a builder processes 500 items at most. Beyond that, a save that submits the list, or an edit page that loads it, fails with a `413` before any item is validated. `max_items_for_processing` sets another limit and `without_max_items_for_processing()` removes it. Neither is `max_items`, a validation rule whose error the user sees on the field.

### Tables, grids and simple items

Each item shows as a card under its heading, which is its `item_label` field's value, or "Item 2" while that value is blank. Three modes lay the items out otherwise:

- **`table([TableColumn::new("Title"), ..])`** shows each item as a row of a table, under columns that head the item form's components in their order. Each cell holds its field without the label, which the column's header shows and screen readers still read out. The panel fails to boot when the table has another number of columns than the item form has components. A `TableColumn` takes `mark_as_required()`, which shows the required mark in its header, `hidden_header_label()`, which leaves the header to screen readers, `wrap_header()`, `alignment(Alignment::End)` and `width("8rem")`, a CSS length. A table wider than the page scrolls sideways rather than squeezing its cells.
- **`grid(2)`** lays the cards out in columns, or in `Breakpoints` whose count follows the screen's width, rather than one under another.
- **`simple(TextInput::new(Link::url).url())`** makes each item the one field it takes, which shows alone between the item's handle and its buttons, without a card or a heading, as a list of links or of email addresses reads best. The items stay objects of the item struct, as `[{ "url": .. }]`, so that the column keeps its type. A list of plain texts is a [`TagsInput`](#tags-and-pairs)'s.

`compact()` fits the items into less room, the table's cells or the cards. `item_numbers()` starts each heading with the item's position, as "2. Ada Lovelace", and a heading longer than its line is cut with an ellipsis unless `without_item_label_truncation()` wraps it.

### Ordering items

The user drags an item by its handle, the grip at the start of its heading, its row or its line. The handle is a button, so the keyboard reaches it too: Space or Enter picks the item up, the arrow keys move it, Home and End take it to the start or the end, Space or Enter drops it, and Escape puts it back where it was. Screen readers hear each step, such as "Dropped Keynote at position 1 of 3.", in the panel's language, and each handle describes the keys. A move changes the field once, when the item drops, and the focus stays on the handle.

- `without_reordering()` keeps the items in the order they were added, for a list whose order means nothing, such as the speakers that a modal appends to a lineup.
- `reorderable_with_buttons()` adds buttons that move an item up and down beside its handle, for a user who moves one item by a step or two.
- A has-many repeater moves its items only with an `order_column`, which holds their order.

The same handle and keys reorder a builder's blocks, the files of a [`FileUpload`](#showing-and-keeping-files) on a list with `reorderable()`, and the tags of a [`TagsInput`](#tags-and-pairs) with `reorderable()`, and each of them takes `reorderable_with_buttons()`. A `KeyValue`'s pairs keep no order: its column is a map, and a database's JSON column orders an object's keys its own way.

### Adding and deleting items

A button under the list adds an item of the item form's defaults, "Add to" and the field's label unless `add_action_label` names it, at the list's start unless `add_action_alignment(Alignment::End)` or `Alignment::Center` places it. `add_between()` also puts a button between each two items that adds one there; a table or a grid adds at its end alone.

- `min_items(1)` and `max_items(8)` bound how many items the value holds. The add button and the clone buttons stop at the maximum, and a save outside the bounds fails on the list.
- A form without a value, such as a create page's or an action's modal, starts with `min_items` blank items, or `default_items(2)` when that is more, so that a modal that needs one item opens with it. An edit page shows the record's items, however few. The panel fails to boot when the start is more than `max_items`.
- `cloneable()` adds a button that copies an item after it.
- Each item has a button that deletes it, which `requires_delete_confirmation()` makes ask first, for items that take a while to fill in. `without_adding()` and `without_deleting()` leave out the buttons that add and delete items, while `min_items` and `max_items` still validate what a save submits.
- `collapsible()` lets the user fold each card to its heading, and `collapsed()` starts them folded. A folded item unfolds when one of its fields has an error.
- `extra_item_actions([ClientAction::copy("Copy email", Speaker::email)])` adds [client actions](actions.md#form-actions) of the item struct to each item, beside its own buttons, which the browser runs on that item's values: `ClientAction::copy` copies a field's value, and `ClientAction::set` fills a field from another as the item's [derived values](#derived-and-transformed-values) do. The panel fails to boot on an action that names a field the item form doesn't hold.

### Blocks

A `Builder` composes a list from blocks of several types. It binds to a `Json<Vec<E>>` column of an enum that derives `halogen::Blocks`, with `#[serde(tag = "type", content = "data")]`, whose variants each hold a struct that derives `halogen::Input`. `block` declares one type of block with its form, which takes only the fields of that variant's struct. A block's form is an item form, with everything above, and its fields name themselves under the block's type, such as `sections.story.post_id`. The server validates each block as it does a repeater's item, and reports its errors under a path such as `sections.0.data.title`.

The user adds a block from a picker, which lists the types in the order the builder declares them, under the list or, with `add_between()`, between two blocks. Each type is a `Block`, such as `IssueSection::sponsor`, which takes options of its own:

- `label("Sponsor")` names it in the picker and on its blocks, rather than the variant's label, and `icon(Icon::BadgeDollarSign)` shows an icon beside that label.
- `group("Media")` files it under a heading of the picker, after the types of no group.
- `max_items(1)` takes at most that many blocks of the type: the picker stops offering it once the list holds them, and a save with more fails on the list, as "The sections field holds at most 1 Sponsor block."

The builder shapes the picker and the blocks:

| Option | Effect |
|---|---|
| `block_picker_columns(2)`, `block_picker_width(Width::Large)` | Lays the picker's types out in columns, or in `Breakpoints` whose count follows the screen's width, each group whole in one column, and lets the picker grow that wide. |
| `searchable()` | Filters the picker's types by label as the user types, in the browser, for a builder of many types. |
| `block_icons()` | Shows each block's icon in its heading, beside its type's label. |
| `without_block_numbers()` | Leaves each block's position out of its heading. |
| `without_block_label_truncation()` | Wraps a long heading rather than cutting it to one line. |
| `block_previews()` | Shows each block's values as a View page would, with a button that opens its form, so a long list reads as the page that it makes. |

A builder takes the repeater's options for adding, ordering and deleting: `min_items`, `max_items`, `add_action_label`, `add_action_alignment`, `add_between`, `cloneable`, `collapsible`, `collapsed`, `without_reordering`, `reorderable_with_buttons`, `without_adding`, `without_deleting` and `requires_delete_confirmation`. Its blocks have no table, grid or simple mode, and since each type has a struct of its own, no extra item actions, and a form without a value starts with no block, whose type only the user can choose. A newsletter issue is made of headings, stories, each of which may be one of the magazine's posts, and one sponsor at most, with its logo, and a late story goes in between the sections around it:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Builder, FileUpload, FileVisibility, Form, Select, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{HeadingBlock, Issue, IssuePolicy, IssueSection, Post, SponsorBlock, StoryBlock};

#[halogen::resource(model = Issue, policy = IssuePolicy, record_title_attribute = Issue::subject)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::number).required().min_value(1).unique(),
            TextInput::new(Issue::subject).required().max_length(150),
            Builder::new(Issue::sections)
                .block(IssueSection::heading.icon(Icon::Heading2), |heading| {
                    heading.components((TextInput::new(HeadingBlock::content).hidden_label().required(),))
                })
                .block(IssueSection::story.icon(Icon::Newspaper), |story| {
                    story.components((
                        Select::relationship(StoryBlock::post_id, Post::title).label("Post"),
                        TextInput::new(StoryBlock::title).required().max_length(150),
                        Textarea::new(StoryBlock::summary).required().rows(3).max_length(500),
                        TextInput::new(StoryBlock::url).label("URL").required().url(),
                    ))
                })
                // An issue pays for itself with one sponsor at most.
                .block(IssueSection::sponsor.icon(Icon::BadgeDollarSign).max_items(1), |sponsor| {
                    sponsor.columns(2).components((
                        TextInput::new(SponsorBlock::name).required().max_length(100),
                        TextInput::new(SponsorBlock::url).label("URL").required().url(),
                        Textarea::new(SponsorBlock::blurb).required().max_length(300).column_span_full(),
                        FileUpload::new(SponsorBlock::logo)
                            .image()
                            .disk("public")
                            .directory("sponsors")
                            .visibility(FileVisibility::Public),
                    ))
                })
                .block_icons()
                .add_action_label("Add a section")
                .add_between()
                .requires_delete_confirmation()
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

Two lighter fields edit lists of text. A `TagsInput` takes short texts, each a chip that the user adds with Enter and removes with its button or with Backspace, and its `suggestions` offer tags without limiting the user to them. `TagsInput::separated(Meetup::keywords, ",")` keeps the tags joined in a `String`, and adds each tag typed or pasted before a separator. Below the `md` breakpoint, the input writes at 16 pixels, so that a phone doesn't zoom in on it.

- `split_keys([SplitKey::Space, SplitKey::Comma])` also adds the tag typed so far on each of those keys, and `SplitKey::Tab` on Tab while the input holds text.
- `tag_prefix("#")` and `tag_suffix(..)` frame each tag in its chip without entering the value, and `color(Color::Info)` colors the chips.
- `min_items` and `max_items` bound how many tags the value holds, and once it holds the maximum, the input takes no more.
- `tag_rules([Rule::alpha_dash(), Rule::max_length(30)])` requires each tag to pass those `laravel::validation::Rule`s, as text, and the error of a failing tag names its place, such as `topics.2`.
- `reorderable()` puts a handle in each chip, which drags the tag or moves it with the keys of [Ordering items](#ordering-items), and `reorderable_with_buttons()` adds buttons that move it back and forward.

A `KeyValue` takes pairs of text, with a `key_label`, a `value_label` and a placeholder for each half. `without_adding()` and `without_deleting()` leave out the buttons that add and delete a row, `without_editing_keys()` keeps the stored keys as they are, and `without_editing_values()` every value. These four shape only the page: the server still writes whatever pairs a request sends, so a set of keys that must hold belongs in the resource's [`rules`](resources.md#rules-that-need-the-user). The pairs are a map, which keeps no order of its own, so they don't reorder.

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

A layout arranges the components it holds and writes nothing itself: its fields are validated and written as the form's own. `form.components((..))` and a layout's `schema((..))` take a tuple of up to 32 components, or an array or a `Vec` of one type, and a long form calls `components` again to add more. A field bound to another model's column doesn't compile, and the error points at that field rather than at the whole list.

| Component | How it shows what it holds |
|---|---|
| `Section::new("Publishing")` | Under a heading, with a `description` and an `icon`, in the form's columns or in `columns` of its own. It takes the styles, the collapsing and the actions of [its options](#options-of-sections-tabs-and-wizards), and on the edit page, with `SaveSectionAction` among its `footer_actions`, it [saves alone](#saving-a-section-alone). With `lazy`, a View page loads its entries once it scrolls into view. |
| `Grid::new()` | In a grid of two columns from `sm` up, of `columns(3)`, or of `Breakpoints` whose count follows the screen's width. |
| `Flex::new().from(Breakpoint::Xl)` | In a row from that breakpoint up, and stacked below it, or without `from`, in a row on every screen. A `Section` or a `Group` with `without_grow()` keeps the fixed width of an aside, and the others share the rest of the row, as a main column and a sidebar do. |
| `Group::new()` | Without a frame, in one column or in `columns(2)`, most often so that one condition shows and hides them together, or so that an aside of a `Flex` row stacks its sections. |
| `Fieldset::new("Address")` | In a border, under a legend, in two columns from `sm` up unless `columns` sets another count. `without_border()` leaves the border out, and the legend heads the fields as a heading. |
| `FusedGroup::new("Postal code and city")` | As one control under one label: side by side in one box, one column each unless `columns` sets the columns that they share, which each field spans one of unless its `column_span` says otherwise. Each field keeps its own label for assistive technology and is validated and written on its own, and their errors show together under the box. |
| `Tabs::new().tab(Tab::new("Profile").icon(..).schema(..))` | One tab at a time, with the open tab kept in the `?tab=` query string, by the slug of its label. `vertical()` lists the tabs beside their content from `md` up, and in a strip above it that scrolls below `md`. After a failed save, each tab shows its count of errors, which screen readers hear with its label, as "Profile, 1 error". |
| `Wizard::new().step(Step::new("Compose").description(..).schema(..))` | One step at a time, with the open step kept in `?step=`, and the form submitted from the last one. When a save's errors belong to an earlier step, the wizard goes back to it. On a phone, the steps read as "Step 2 of 3", and on the View page every step opens from the list of steps. |
| `Callout::new("..")` | A notice among the fields, with a `description`, and a `status` that sets its color and icon, or a `color` and an `icon` of its own, gray with neither. `footer_actions` places [form actions](actions.md#form-actions) under its description, and `control_actions` at the end of its heading's row. |
| `Actions::new().add::<LocateOnMap>()` | A row of [form actions](actions.md#form-actions) among the fields, for actions that belong to no single field, such as "Locate on map" under a venue's address. `add_client` adds one that the browser runs alone. |

The form places its components on a grid: two columns from the `sm` breakpoint up unless `form.columns(..)` sets others, and a single column below the first breakpoint that sets them. On the form's own grid, and in a `Section`, a `Tab` or a `Step` that keeps the form's columns, each component spans every column unless its `column_span` says otherwise. In a layout with columns of its own, a `Grid`, a `Group`, a `Fieldset`, or a `Section`, a `Tab` or a `Step` with `columns`, each component spans one column unless its `column_span` widens it. A layout takes its own place on its parent's grid with `column_span` and `column_start`, and every layout but a `Flex` row with `column_span_full` too.

`Section`, `Grid`, `Fieldset`, `Group` and `Tabs` take `inline_label()`. From the `sm` breakpoint up, each field inside then puts its label beside its input, in a third of the row, with the input, its helper text and its error in the other two thirds. Below `sm`, the labels return above their inputs, so a phone gives the input the whole width. A short settings form reads best this way, and that's how The Forge's Settings page lays out its publication's name, tagline and contact address.

Every layout shows and hides as a field does, and so does each `Tab` of a set of tabs and each `Step` of a wizard. `hidden_on(Operation::Create)` leaves it off a page, `visible_when` and `hidden_when` take a [condition](#conditions), and `visible_to(UserPolicy::manage_api_tokens)` shows it only to the users whom a policy method allows. Whatever hides a layout hides its components with it. A user whom `visible_to` denies receives neither the layout nor its fields, and the server neither validates nor writes them, as with The Forge's "API access" section for anyone but an admin. A layout whose components are all hidden doesn't show either, so no empty section, tab or step is left on the page, and a wizard skips a step that its conditions hide.

### The form's width and contents

A form spans the page's content width, as the relation managers below it do, and its sections stand on the page with no card around them. `form.max_width(Width::FourExtraLarge)` bounds a short form whose fields would otherwise stretch across a wide screen, with a `halogen::form::Width` from `Width::Small` to `Width::SevenExtraLarge`, or `Width::Full`. The setting belongs to the form, so a custom page's form, such as The Forge's Settings page, takes it as a resource's form does. `form.table_of_contents()` lists the headings of the form's sections above them, as links that jump to each, for a long form such as an article's.

A post is written in a wide column beside an aside that keeps its publishing details in view, and its form opens with the list of its sections. A venue's address sits in a fieldset, with the postal code and city fused into one control, beside the action that finds the address on the map:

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

### Options of sections, tabs and wizards

Beside its heading, description and icon, a **section** takes these options:

- `columns(..)` lays its components out in columns of its own, each spanning one unless it says otherwise. Without it, the section uses the form's columns.
- `collapsible()` lets the user collapse it, and `collapsed()` starts it collapsed and opens it again when one of its fields has an error. `persist_collapsed()` makes it collapsible and has the browser remember whether the user collapsed it, on every page that shows it.
- `aside()` sets the heading and the description beside the components from `md` up, as a settings page does.
- `compact()` draws it tighter, for a section in a narrow column, and `secondary()` draws it with less weight, on the inset surface, for what matters less than the rest of the form.
- `header_actions(Actions::new().add::<PublishNow>())` places form actions beside its heading, and `footer_actions` places them under its fields.

A set of **tabs** takes the following:

- `active_tab(2)` opens the tab at that position, counted from one, when the URL names none. Otherwise the first tab opens, as it also does when no tab sits at that position or the user may not see it.
- `persist_tab()` has the browser remember which tab the user opened, and reopen it on their next visit to a URL that names none.
- `without_container()` drops the box around the tabs and their content, for tabs that a section already holds.
- A `Tab` takes an `icon`, `columns` of its own, a `badge` such as "New" in a `badge_color`, gray unless set, and `badge_count(User::categories)`, which counts the items that a relationship field of the tab holds as the user picks them, as a staff member's Beats tab does in [Saving a section alone](#saving-a-section-alone).

A **wizard** takes the following:

- `skippable()` lets the user open any step from the list of steps without validating the steps before it, and `skippable_on(Operation::Edit)` allows that on one page only, as for an issue that has been through every step once. The save still validates every field.
- `start_on_step(2)` opens that step when the URL names none, falling back to the first one as `active_tab` does.
- `submit_label("Schedule")` words the last step's submit button instead of the page's own.
- `completed_icon(Icon::CircleCheck)` marks the steps that the user has completed with that icon instead of a check.
- A `Step` takes a `description`, an `icon` shown in place of its number, and `columns` of its own.

### Wizards

A wizard's "Next" sends the step's fields to the form's own `store` or `update` route as a [Precognition](https://laravel.com/docs/precognition) request. The server authorizes the request as it would the save, validates those fields alone and stops before any write, and it allows 60 Precognition requests a minute per user. A form with a wizard puts its buttons in the wizard's last step, instead of the [sticky bar](resources.md#saving-the-form) of other forms. Here, an editor composes a newsletter issue, whose note greets each reader by name, then schedules it for later, after the checks that a sent issue can't undo. Only the mailing marks an issue sent, so its status shows that choice without offering it:

```rust
# use app::*;
use halogen::form::prime::UnorderedList;
use halogen::form::{
    Callout, Date, DateTimePicker, Form, Operation, Radio, RichEditor, RichEditorTool, Step, TextInput, Wizard, field,
};
use halogen::table::{Table, TextColumn};
use halogen::{HasOptions, Icon, Status};

use crate::models::{Issue, IssuePolicy, IssueStatus, SubscriberTag};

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
                        // Email clients mangle tables, and the note greets each reader by name.
                        RichEditor::new(Issue::intro)
                            .label("Editor's note")
                            .toolbar_buttons(&[
                                &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                                &[RichEditorTool::BulletList, RichEditorTool::OrderedList],
                                &[RichEditorTool::MergeTags],
                                &[RichEditorTool::Undo, RichEditorTool::Redo],
                            ])
                            .merge_tags(SubscriberTag::options()),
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

On the edit page, a section with `SaveSectionAction` among its `footer_actions` gets a Save button under its fields. The button sends only that section's fields, with the version that the page opened at, through the same update as the page's own save, with its policy, validation, hooks, [version check](resources.md#stale-saves) and toast. The other fields keep the user's changes in the form, unsaved, and the page stays on the record. A staff member's settings form a vertical list of tabs: the password, typed twice, saves on its own while changes to the profile wait, and the Beats tab counts the sections the member covers:

```rust
# use app::*;
use halogen::Icon;
use halogen::action::SaveSectionAction;
use halogen::form::{CheckboxList, Form, Operation, Section, Tab, Tabs, TextInput, Textarea};
use halogen::table::{Table, TextColumn};
use serde::{Deserialize, Serialize};

use crate::models::{Category, User, UserPolicy};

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
                )),)))
            // The count follows the boxes as they are ticked.
            .tab(
                Tab::new("Beats")
                    .icon(Icon::Folder)
                    .badge_count(User::categories)
                    .schema((CheckboxList::belongs_to_many(User::categories, Category::name)
                        .label("Beats")
                        .searchable()
                        .columns(2),)),
            ),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

### Content among the fields

A few components display something among the fields and write nothing. Every one of them takes `column_span`, `column_span_full`, `column_start`, `hidden_on`, `visible_when` and `hidden_when`:

| Component | What it shows |
|---|---|
| `EmptyState::new("No sponsor yet")` | A placeholder for what has nothing to show yet, with a `description` and an `icon`. |
| `prime::Text::new("..")` | A line of text, muted unless `color` sets a color. |
| `prime::Icon::new(Icon::Lock)` | An icon, which is decorative unless `label` says what it means, for assistive technology to read and a tooltip to show. |
| `prime::Image::new(url, alt)` | An image with its text alternative, or with `prime::Image::decorative(url)` one that assistive technology passes over, as wide as its column unless `width` and `height` size it. |
| `prime::UnorderedList::new([..])` | A bulleted list of lines, such as the checks before a step. |

The primes live in `halogen::form::prime`. For a notice with a heading and a status, use a [`Callout`](#layouts), and for a value of the record, an [entry](entries.md#entries-in-forms).

## Validation

Each rule of a field runs on the server, in Laravel for Rust's validator:

| Rules | What they check |
|---|---|
| `required()`, `required_on(Operation::Create)` | That the field has a value, on every page or on one. Text that is only whitespace has no value once the field [trims](#trimming-and-stripping) it. |
| `required_if(Post::stage, Stage::Ready)`, `required_unless`, `required_with(Post::title)`, `required_without`, `required_if_accepted(Speaker::keynote)` | That the field has a value while another field equals a value, doesn't, has a value, has none, or is switched on, as Laravel's rules of those names do. Each is a [condition](#conditions) that the browser evaluates too, so the field's [mark](#the-required-mark) shows as the other field changes; `required_if` and `required_unless` type the value by the column, and `required_if_accepted` takes a `bool` column. Calls add up, and any one of them requires the field. |
| `unique()`, `unique_where(\|rule\| ..)` | That no other row of the model's table, on its connection, holds the value, leaving out the record being edited. `unique_where` narrows the rows it compares through laravel-rust's `Unique` builder. |
| `distinct()` | In a list's items, that no other item holds the value (see [Lists and blocks](#lists-and-blocks)). |
| `exists_in(Category::id)`, `exists_in_where(Category::id, \|rule\| ..)` | That some row of another model's table holds the value in that column, which the column's type checks at compile time. `exists_in_where` narrows the rows through laravel-rust's `Exists` builder, as in `\|rule\| rule.filter(Category::parent_id.is_null())`. A field that chooses a related record does better as a [relationship select](#relationships), which offers only the records that the user may choose. |
| `min_length`, `max_length`, `length`, `regex`, `not_regex`, `alpha`, `alpha_num`, `alpha_dash`, `ascii`, `uuid`, `ulid`, `ip`, `ipv4`, `ipv6`, `mac_address`, `json`, `hex_color`, `one_of`, `not_one_of` | The length of the text, its shape, or its value. |
| `starts_with(["https://"])`, `ends_with`, `doesnt_start_with`, `doesnt_end_with` | That the text starts or ends with one of the values, or with none of them. |
| `confirmed()`, `same(User::email)`, `different(User::email)`, `prohibited()`, `prohibited_if`, `prohibited_unless`, `prohibits` | The value against the values of other fields, each named by its typed column; `confirmed()` compares `password` with the `password_confirmation` field, which is most often an [extra input](resources.md#extra-inputs) of the resource. Numbers and dates compare in their own ways (see [Text](#text) and [Dates and times](#dates-and-times)). |
| `rule(Rule::lowercase())` | Whatever another `laravel::validation::Rule` checks. |

`validation_attribute("stream address")` sets the name that the field's messages use, and `validation_message(RuleKind::Unique, "..")` rewords the messages of one kind of rule. A `regex` or `not_regex` pattern that fails to compile stops the panel's boot. A rule that depends on the acting user or on the record goes in the resource's [`rules`](resources.md#rules-that-need-the-user).

Every form of the panel switches off the browser's own validation, so the user never meets its bubbles, worded by the browser and in its language. The server's errors appear under their fields, each linked to its input for screen readers, and the page moves the focus to the first one. The browser still learns a field's `required`, its length limits, its `pattern`, a number's bounds and step, and the input's type, which assistive technology announces and phone keyboards adapt to. A `regex` reaches the browser as a pattern that JavaScript compiles with its `v` flag, so anchor the pattern, and escape a `-` at the end of a character class. While a save runs, its button shows a spinner over its label, keeps its width, and stays focused but disabled, so the form can't be submitted twice.

No two of The Forge's top-level categories share a name, and a category's slug keeps clear of the website's own paths. A staff member types a password twice, the second time into a confirmation that no column stores:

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

A field with `live_validation()` asks the server about its value as soon as the user leaves it after a change, so its error appears before the form is submitted, as with a category's taken slug or a staff member's taken email address in the sample above. The question is a [Precognition](https://laravel.com/docs/precognition) request to the form's own `store` or `update` route that names that one field. The server authorizes it as it would the save, validates the field by all its rules, `unique` included, against the values that the save would send, and stops before any write. A [current password](#masks-suggestions-and-copying) waits for the save, so these questions never spend its budget of guesses.

- The browser holds requests back while the user moves quickly from field to field, and sends none for a value that the server has already checked.
- Leaving a field without changing it sends nothing.
- Once the server accepts the changed value, the field's error disappears.

`FormDefaults::new().live_validation()` makes every field of the panel's forms validate this way (see [The panel's form defaults](#the-panels-form-defaults)), and a field's `without_live_validation()` leaves that field to the save. Live validation runs on a resource's create and edit pages, in a relation manager's form and on schema pages, while an action's modal leaves its fields to the run. Its requests count against the same throttle as other Precognition requests, 60 a minute per user.

## Who sees and changes a field

Unless told otherwise, a field shows on the create, edit and View pages to everyone who opens them, and the create and edit pages let them change it. These options narrow that:

| Option | Effect |
|---|---|
| `hidden_on(Operation::Edit)`, `visible_on(Operation::View)` | Leaves the field off one of the three pages, or off every page but one. |
| `disabled()`, `disabled_on(Operation::Edit)` | Disables the field on every page, or on one. |
| `read_only()` | Shows the value without any way to change it. |
| `visible_to(PostPolicy::feature)` | Shows the field to the users whom the policy method allows, and to no one else. |
| `editable_by(PostPolicy::publish_posts)` | Shows the field to everyone, and lets only the users whom the policy method allows change it; the others see it read-only. |

A field that a page hides, disables or shows read-only submits nothing from that page, and the server neither validates nor writes whatever a request sends for it there. An edit keeps the record's value, and a create leaves the column to its database default or to a hook. `visible_to` and `editable_by` take a `#[policy]` method without a record, which the server calls both while it builds the page and while it validates. A user whom `visible_to` denies receives neither the field nor its value, on any page or in another resource's [option form](#creating-and-editing-the-related-record-in-place). A create page's URL [fills](resources.md#linking-to-a-resources-pages) only the fields that the user sees and may change.

A post's fee, grouped as the magazine's invoices write đồng, shows to admins only, a contributor sees the post's category without changing it, and the post's policy decides who publishes the post and who features it:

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

`Hidden` writes a value that no page shows: its default from the create page, and the record's own value from the edit page. It still arrives from the browser like any other input, though, so the user can change it.

A value that isn't the user's to choose, such as a post's author, takes `Hidden::fill_on_create` instead. `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes what the closure returns for the user who creates the record, whatever the input says.

- No page shows or sends it, and an update leaves the column untouched. To show the value on the edit and View pages, add another field of the same column hidden on the create page, as the read-only author select under [Relationships](#relationships) is.
- It serves as the default of a column that the model requires.
- Its closure takes the panel's user type; a closure over any other type is a server error when a create runs.

A check that depends on both the user and the submitted values goes in the resource's [`rules`](resources.md#rules-that-need-the-user).

### Disabling the whole form

A form can stop changing its record altogether. `Form::disabled_when(condition)` takes a [condition](#conditions) over the stored record that the edit page opens, as in `form.disabled_when(field(Post::published).is_true())`. While it holds, the edit page shows every field read-only, and an update writes none of them. The create page has no record to read, so it never disables the form.

A resource's [`form_locked`](resources.md#locking-the-form) locks the form the same way, deciding from the record and the user. It shows a warning above the fields that gives the reason, and refuses the update with that reason, which suits a lock that the user should understand, such as The Forge's sent issues.

Either way, the form's schema says that it is locked, and the page drops its Save button, its ⌘S or Ctrl+S shortcut and its autosave, so the user is never offered a save that the server would refuse.

## Conditions

A condition reads the form's values and decides, as the user types, whether a field shows, is required or is disabled: `visible_when`, `hidden_when`, `required_when` and `disabled_when` each take one. A condition starts from `halogen::form::field` and combines with others through `and`, `or`, and `not` or `!`. What a condition can ask depends on its column's type, so asking something that the column doesn't support fails to compile, with a note that names the columns that do:

| Condition | On columns of | Holds when the field's value |
|---|---|---|
| `field(Issue::status).eq("scheduled")`, `field(Post::stage).is_in(["in_review", "ready"])` | Every type | Equals the value, or one of the values. A list matches `is_in` when any of its items does. |
| `field(Post::cover).filled()`, `field(Post::cover).blank()` | Every type | Has content, or has none. `null`, blank text, an empty list and an empty object are blank, while `false` and `0` are filled. |
| `field(Post::published).is_true()` | `bool` | Is `true`. |
| `field(Meetup::capacity).gt(100)`, `gte`, `lt`, `lte` | Numbers, `Timestamp`, `civil::Date` and `civil::DateTime`, and their `Option`s | Is above, at least, below or at most a value, or the value of another field, as in `field(Meetup::reserved_seats).gte(field(Meetup::capacity))`. |
| `field(Post::title).contains("Rust")`, `field(Meetup::stream_url).starts_with("https://")` | `String`, `Option<String>` | Contains the text, or starts with it, case-sensitively. |
| `field(Meetup::languages).count_gt(1)` | Lists | Holds more items than the count. |

The column's type also bounds what a comparison takes. A number compares with a number of any type or with a number field, and a date with a value or a field of its own type, such as `field(Post::published_at).lt(Timestamp::now())`, so comparing a number with a date, or an instant with a calendar date, doesn't compile. A field without a value compares with nothing: every comparison fails for it, and the comparison's `not` holds. A select's value compares as the text it submits, so `eq("ready")` matches the `Stage::Ready` option, while a select of numbers compares as numbers.

Every condition is evaluated twice: by the browser while the user edits the form, with no request and none of your code, and by the server as it validates. A field that a condition hides or disables is neither validated nor written, and other conditions read it as `null`. When conditions read one another in a cycle, even through a field that a comparison reads, the panel fails to boot.

A condition on a layout shows and hides every component inside, as the `Group` below does with an online meetup's stream, whose address must start with `https://`. A `Callout` with a condition shows its notice only while the condition holds, as the meetup's warning does once the sponsors' seats take up the whole capacity:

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

`dehydrated_when_hidden()` keeps a field's value while a condition hides it. The form submits the value, the server validates and writes it as it would a visible field's, and other conditions read it. That suits a value that a later choice merely puts out of sight, which the record keeps for when the choice changes back. The option concerns conditions only: a field that its page hides, or that is disabled or read-only, still submits nothing.

## Derived and transformed values

A field's value doesn't always come straight from what the user typed. It can follow other fields while the user types, and it can change shape on its way to the database and on its way back to the page.

### Following other fields

`derive_from(Category::name, Derive::Slug)` fills a `TextInput` or a `Textarea` from another text field as the user types, until the user edits it themselves:

| `Derive` | What it fills in |
|---|---|
| `Derive::Slug` | A URL slug of the other field |
| `Derive::Copy` | The other field as it stands |
| `Derive::Lowercase`, `Derive::Uppercase` | The other field in one case |
| `Derive::Trim` | The other field without the whitespace around it |

`derive_from_template((Post::title, Post::excerpt), "{}: {}")` fills it from several fields. Each `{}` takes the next column's value, or nothing while that field is empty, and `{{` and `}}` write braces. A template whose `{}` don't match its columns one for one fails the boot.

The browser derives the value, and the server validates it like any other. A field whose value, when the page opens, differs from what it would derive, such as a slug that the user edited earlier, starts out as edited. A `ClientAction::set` beside the field derives it again on request, such as after a rename (see [Actions beside a field](#actions-beside-a-field) and [Form actions](actions.md#form-actions)).

### On the way to the database and back

On its way to the database, a submitted value passes through these steps:

1. The field's [stripping and trimming](#trimming-and-stripping) remove from its text what doesn't belong there.
2. Each `dehydrate_state(|value| ..)` step rewrites the JSON value that the form sent, as The Forge lowercases a subscriber's email address.
3. The field's [rules](#validation) validate the result.
4. Each `mutate_dehydrated_state(|email: String| ..)` hook changes the valid value, typed as the column's value.
5. The resource writes the value through the model's setter, or for an [extra input](resources.md#extra-inputs), hands it to the resource's hooks.

On its way to the create, edit and View pages, a value passes through these:

1. `after_state_hydrated(|name: String| ..)` hooks change the value, typed as its column's value: the stored value on the edit and View pages, the value of an extra input that the record carries, and the field's [default](#defaults) on the create page.
2. Each `format_state(|value| ..)` step rewrites the JSON value that the page displays, such as an amount in cents shown as a price.

Calling any of these four again adds a step after the earlier ones. A typed hook over another type than the column's fails the boot, and a stored value that doesn't decode as the column's type is a server error when the hook runs.

A change that touches several values at once, reading the whole form and the record, belongs in the resource's [`mutate_before_create`, `mutate_before_save` and `mutate_before_fill`](resources.md#changing-the-forms-data) hooks, and a value that the form carries without showing it belongs to a [`Hidden`](#values-that-no-page-shows) field.

As the editor types a tag's name, its handle follows, and a subscriber's address goes into the database in lowercase:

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

A live field lets the server adjust the form while the user fills it in, so the form can complete or correct its fields from the database along the way. `after_state_updated` makes a field live. When the user changes the field, the browser sends the form's state to the server, which runs the hook and answers with what the hook changed. The hook is an `async fn`, or an async closure such as `async |state: &mut FormState<Meetup>, user: &User| { .. }`, that takes the form's `FormState` and the panel's user and returns `laravel::Result<()>`.

Once the organiser picks a meetup's venue, The Forge fills in the meetup's capacity from the room's:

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
| `set_hidden`, `set_required`, `set_disabled` | Hides, requires or disables the field on the page, or undoes that. A field that a hook hides or disables submits nothing, and one that it requires gains its [mark](#the-required-mark). |
| `operation()` | Returns the page that the form is on: `Operation::Create` or `Operation::Edit`. |

The field decides how often its state goes out:

- `live()`, the default, sends the state on every change of the value.
- `live_on_blur()` sends it when the user leaves the field after changing it.
- `live_debounced(Duration::from_millis(500))` sends it once the value has stayed unchanged for that long, which suits a text input.

These options do nothing on a field without `after_state_updated`.

The state goes to `{panel}/{resource}/form-state`, a route that writes nothing and authorizes each request as the page's save would: with the policy's `create` on the create page, and with its `update` of the record on the edit page, within the resource's query scope. A user who may not save the form gets a `403`, and a record outside the scope is a `404`. The hook reads only the fields that the page shows the user, and what it sets reaches only the fields that the user may change, so a field that the user may not change isn't live for them. These requests share the throttle of [live validation](#validating-as-the-user-goes), 60 a minute per user.

The page keeps the user's edits and the saves in order:

- Whatever the user types into a field while a change is in flight is kept.
- An answer overtaken by a later change or by a save is dropped.
- A save first sends any change still waiting out its debounce, and goes once the changes before it are answered, so the form saves what the hook set. A change waits for a running save in the same way.

A hook changes only what the page shows. The save still validates by the fields' own rules and conditions, which the server evaluates again, so a field that a save must leave out or require takes `visible_when`, `disabled_when` or `required_when`, and the hook sets the values that those conditions read. A [condition](#conditions) shows or hides a field without any request, which a hook can't.

Only a resource's create and edit forms send their state, so a live field in an action's modal, on a schema page, in a dashboard's filters, in a relation manager's form, or in a repeater's or a builder's item fails the boot. A test changes a live field as the browser does and asserts on what its hook set (see [Live fields](testing.md#live-fields) in the testing guide).
