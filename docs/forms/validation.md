---
title: Validate input
description: Validate forms with field rules and typed resource rules, customize server messages, and check changed fields before submission.
type: how-to
related:
  - forms/field-basics
  - forms/conditions
  - forms/text-input
  - core-concepts/writes
  - testing/forms
prerequisites:
  - forms
filament: Validation
---

Refuse a value the record mustn't hold, with an error under its field in the server's words, before anything is written.

Before you start: the rules on this page chain on a field, as [Field basics](field-basics.md) shows.

## Add rules to a field

A field's rules chain on its constructor. Shop's products need a name, a slug that reads well in a URL, and a SKU that no other product has:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .max_length(255)
                .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
                .unique(),
            TextInput::new(Product::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .alpha_dash()
                .unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Every rule runs on the server, in Laravel for Rust's validator, when the form saves. A failed save returns the user to the form with each error under its field, and nothing is written. The field also decodes its value as its column's Rust type, so a value of the wrong type, such as `"abc"` for the price, is an error on the field and never reaches the database.

The browser learns what it can from the rules: `required`, the length limits, a pattern, a number's bounds and step, and the input's type. Assistive technology announces them and phone keyboards adapt to them, while the check stays the server's.

## Require a value

`required()` requires a value on the create and edit pages, and `required_on(Operation::Create)` on one page only. Text that is only whitespace has no value once the field [trims](text-input.md#trim) it, so `"   "` fails `required`.

A field can also be required while other fields hold some values. Each of these is a condition the browser evaluates too, so the field's required mark comes and goes as the other field changes:

| Rule | Requires the field while |
|---|---|
| `required_if(Order::status, OrderStatus::Shipped)` | the other field holds the value, typed by its column |
| `required_unless(Order::status, OrderStatus::Pending)` | the other field doesn't hold the value |
| `required_with(Customer::phone)` | the other field has a value |
| `required_without(Customer::email)` | the other field has none |
| `required_if_accepted(Product::featured)` | the other field, a `bool`, is on |
| `required_when(condition)` | the [condition](conditions.md#require-a-field-under-a-condition) holds |

Calls add up: any one of them requires the field. An order that ships needs its ship date:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;
use crate::models::{Order, OrderStatus};
# fn main() { let _ =
DateTimePicker::new(Order::shipped_at).required_if(Order::status, OrderStatus::Shipped)
# ; }
```

## Check the text [#text-rules]

`TextInput`, `Textarea` and `MarkdownEditor` take these rules on a text column:

| Rule | Checks |
|---|---|
| `max_length(n)`, `min_length(n)`, `length(n)` | The number of characters. `min_length` and `length` only check a value that's given. |
| `regex(pattern)`, `not_regex(pattern)` | That the text matches the pattern, or doesn't. |
| `alpha()`, `alpha_num()`, `alpha_dash()` | Letters only, letters and digits, or those with `-` and `_`, in any script. |
| `ascii()` | ASCII characters only. |
| `starts_with([..])`, `ends_with([..])` | That the text starts or ends with one of the values. |
| `doesnt_start_with([..])`, `doesnt_end_with([..])` | That it starts or ends with none of them. |
| `one_of([..])`, `not_one_of([..])` | That the text is one of the values, or none of them. |
| `uuid()`, `ulid()` | A UUID or a ULID. |
| `ip()`, `ipv4()`, `ipv6()`, `mac_address()` | A network address of that kind. |
| `json()` | Text that parses as JSON. |
| `hex_color()` | A color such as `#3654d5`: `#` and 3, 4, 6 or 8 hexadecimal digits. |

A `TextInput` also has `email()`, `tel()` and `url()`, which check the format as they set the input's kind (see [`TextInput`](text-input.md#kinds-of-input)). Numbers take `min_value`, `max_value`, `multiple_of` and the comparisons `gt`, `gte`, `lt` and `lte` with another number field, and dates take their own bounds (see [`DateTimePicker`](date-time-picker.md)).

A slug stays clear of the store's own paths:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Category;
# fn main() { let _ =
TextInput::new(Category::slug)
    .required()
    .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
    .not_one_of(["cart", "checkout", "search", "admin"])
# ; }
```

A `regex` or `not_regex` pattern that doesn't compile stops the panel's boot. The browser checks the same pattern with JavaScript's `v` flag, so anchor it with `^` and `$` for both to agree, and escape a `-` at the end of a character class, as in `[a-z\-]`.

## Keep a value unique

`unique()` requires a value that no other row of the model's table holds, on the model's connection. On the edit page, the record being edited doesn't count, so it keeps its own value.

`unique_where` narrows the rows it compares, through laravel-rust's `Unique` builder for the column, which already leaves the edited record out. This rule compares a category's name with top-level categories only:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{RuleKind, TextInput};
use crate::models::Category;
# fn main() { let _ =
TextInput::new(Category::name)
    .required()
    .max_length(255)
    .unique_where(|rule| rule.filter(Category::parent_id.is_null()))
    .validation_message(RuleKind::Unique, "A top-level category has this :attribute.")
# ; }
```

In a repeater's or a builder's items, `distinct()` requires a value that no other item holds (see [`Repeater`](repeater.md)).

## Check a value against another table

`exists_in(Category::id)` requires a value that some row of another model's table holds in that column, and the column's type is checked at compile time. `exists_in_where` narrows the rows through laravel-rust's `Exists` builder, as in `exists_in_where(Category::id, |rule| rule.filter(Category::parent_id.is_null()))`.

A field that picks a related record does better as a [relationship select](relationship-select.md): it offers only the records the user may see, and checks the choice against the related resource's scope.

## Compare with other fields

These rules read another field's value, named by its typed column:

| Rule | Checks |
|---|---|
| `confirmed()` | That the field named after this one with `_confirmation` holds the same value, as `password_confirmation` for `password` |
| `same(column)`, `different(column)` | That the value equals another field's, or doesn't |
| `prohibited()` | That the field is left empty |
| `prohibited_if(column, value)`, `prohibited_unless(column, value)` | That it's left empty while another field holds a value, or unless it does |
| `prohibits(column)` | That another field is left empty while this one is filled |

The `_confirmation` field of `confirmed()` is most often an [extra input](extra-inputs.md#confirm-a-value-typed-twice), which the record never stores.

## Add any other rule

`rule(..)` takes any `laravel::validation::Rule`, for a check that no modifier covers:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use laravel::validation::Rule;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).rule(Rule::uppercase())
# ; }
```

The browser doesn't learn a rule added this way, so prefer a modifier where one exists.

## Check what depends on the user or the record

A field's rules see nothing but the form's values. The resource's `rules` function adds checks that depend on the acting user, or on the record under edit, which is `None` on the create page. At Shop, the staff ship orders but only an admin cancels one:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, Rule, Rules, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::HasOptions;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20),
            Select::new(Order::status).options(OrderStatus::options()).required(),
        ))
    }

    /// Only an admin cancels an order.
    fn rules(user: &User, _order: Option<&Order>) -> Rules<Order> {
        if user.is_admin() {
            return Rules::new();
        }
        Rules::new().field(Order::status, [Rule::not_one_of([OrderStatus::Cancelled])])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

These rules run with the fields' own, and each error shows under the field its rule names. `Rules<Order>` names the model's typed columns and each `Rule` takes values of its column's type, so a misspelt column or a value of the wrong type fails to compile. Any `laravel::validation::Rule` converts into a `Rule`, as in `Rule::from(laravel::validation::Rule::max_length(40))`. A rule on a column that no field of the form writes stops the boot, since no input could reach it.

A check that needs the database or the record's other values and decides whether to write at all belongs in a [`before_save` hook](../resources/lifecycle-hooks.md).

## Word the messages

`validation_attribute("ship date")` names the field in its messages, in place of its label, as in "The ship date field is required." `validation_message(RuleKind::Unique, "..")` replaces the message of one kind of rule, and may name the field as `:attribute`. `RuleKind` lists every rule a modifier adds, from `RuleKind::Required` and `RuleKind::MaxLength` to `RuleKind::Regex` and `RuleKind::OneOf`.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, RuleKind};
use crate::models::{Order, OrderStatus};
# fn main() { let _ =
DateTimePicker::new(Order::shipped_at)
    .required_if(Order::status, OrderStatus::Shipped)
    .validation_attribute("ship date")
    .validation_message(RuleKind::Required, "A shipped order needs its :attribute.")
# ; }
```

## Validate a field as the user leaves it

`live_validation()` asks the server about a field as soon as the user leaves it after changing it, so a taken SKU shows its error before the form is submitted:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).required().max_length(32).unique().live_validation()
# ; }
```

The question is a [Precognition](https://laravel.com/docs/precognition) request to the form's own `store` or `update` route that names that field alone. The server authorizes it as it would the save, validates the field by all its rules, `unique` included, against the values the save would send, and stops short of any write.

- The browser holds requests back while the user moves from field to field in quick succession, and sends none for a value the server has already checked.
- A field left without a change sends nothing.
- The field's error goes away once the server accepts the changed value.
- A [current password](text-input.md#current_password) waits for the save, so these requests never spend its guesses.

`FormDefaults::new().live_validation()` validates every field of the panel this way (see [The panel's form defaults](field-basics.md#the-panels-form-defaults)), and a field's `without_live_validation()` leaves that field to the save. It runs on a resource's create and edit pages, in a relation manager's forms and on schema pages; an action's modal checks its fields when it runs. Each user may send 60 of these requests a minute, shared with the panel's other Precognition requests.

## How errors show

Every form of the panel turns the browser's own validation off, so the user never meets its bubbles, worded by the browser and in its language. The server's errors show under their fields, each linked to its input for screen readers, and the page moves the focus to the first. A [tab](tabs.md) shows how many errors it holds, and a [wizard](wizard.md) goes back to the step with the first error. While a save runs, its button shows a spinner over its label, keeps its width, and stays focused but disabled, so the form can't be submitted twice.

## Troubleshooting

### The panel doesn't boot after adding a `regex`

The pattern doesn't compile as a Rust regular expression, and the boot error names the field and the pattern:

```text
`sku` has an invalid regex `[A-Z`: regex parse error: …
```

Check the brackets and the escaping: in a Rust string, `\d` is written `r"\d"` or `"\\d"`.

### The browser accepts a value the server refuses, or the other way round

The server checks a `regex` as written, while the browser checks the whole value against it with JavaScript's `v` flag. Anchor the pattern with `^` and `$`, and escape a `-` at the end of a character class.

### A field with rules is never validated

A field that its page hides, disables or shows read-only, or that a condition hides, submits nothing, so its rules never run. Use [`dehydrated_when_hidden`](conditions.md#keep-a-hidden-fields-value) for a field hidden by a condition. A page-hidden, disabled or read-only field stays excluded even with resource rules.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [`TextInput`](text-input.md)
- How-to: [Show, hide and disable fields](conditions.md)
- Concept: [The life of a write](../core-concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
