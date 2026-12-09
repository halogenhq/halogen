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

Reject invalid input before a record is written, and show the server’s errors beneath the affected controls.

Before you start: [Field basics](field-basics.md) explains how to configure a field in a resource form.

## Add rules to a field

Place the constraints on the field that receives the value:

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

Laravel for Rust's validator runs these rules on save. Failed validation writes nothing and returns errors to the form. Halogen also decodes each value as the column's Rust type, so text such as `"abc"` cannot reach a price column.

The schema carries browser constraints where available: requirements, length limits, patterns, numeric bounds and input kinds. These guide keyboard entry and assistive technology; the server remains responsible for accepting input.

## Require a value

`required()` applies on Create and Edit; `required_on(Operation::Create)` applies only on Create. [Trimming](text-input.md#trim) treats whitespace-only text as empty.

| Rule | Requires the field while |
|---|---|
| `required_if(Order::status, OrderStatus::Shipped)` | the other field holds the value, typed by its column |
| `required_unless(Order::status, OrderStatus::Pending)` | the other field doesn't hold the value |
| `required_with(Customer::phone)` | the other field has a value |
| `required_without(Customer::email)` | the other field has none |
| `required_if_accepted(Product::featured)` | the other field, a `bool`, is on |
| `required_when(condition)` | the [condition](conditions.md#require-a-field-under-a-condition) holds |

Conditional rules read another field in the same form. This shipped order requires its ship date:

```rust,standalone_crate {preview="A Shipped status select and Shipped at picker with a required asterisk."}
# use app::*;
use crate::models::Order;
use crate::models::OrderStatus;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .required_if(Order::status, OrderStatus::Shipped),
    ))
}
# fn main() {}
```

Requirements accumulate. A value is required whenever any of its requirements matches.

## Check the text [#text-rules]

Use these rules on text columns in `TextInput`, `Textarea` or `MarkdownEditor`:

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

[`TextInput`](text-input.md#kinds-of-input) adds email, telephone and URL validation through its input-kind methods. Numeric fields provide bounds, multiples and comparisons. [`DateTimePicker`](date-time-picker.md) provides date constraints.

Use text rules to keep slugs away from reserved store paths:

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

Invalid Rust regular expressions stop boot. Browser patterns use JavaScript's `v` flag and match the entire value. Anchor server expressions with `^` and `$` for equivalent matching, and escape a trailing hyphen in a class, such as `[a-z\-]`.

## Keep a value unique

`unique()` checks the model’s connection and table while excluding the edited record. Use `unique_where` to narrow the Laravel for Rust `Unique` query without losing that exclusion:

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

Within [`Repeater`](repeater.md) items and builder blocks, `distinct()` checks for duplicates among sibling items.

## Check a value against another table

Require a matching row with `exists_in(Category::id)`. Column compatibility is checked during compilation. Narrow the lookup with `exists_in_where(Category::id, |rule| rule.filter(Category::parent_id.is_null()))`.

Use a [relationship select](relationship-select.md) when choosing a related record. It both offers and validates records through the related resource's scope.

## Compare with other fields

Use typed columns to compare the values that a form submits:

| Rule | Checks |
|---|---|
| `confirmed()` | That the field named after this one with `_confirmation` holds the same value, as `password_confirmation` for `password` |
| `same(column)`, `different(column)` | That the value equals another field's, or doesn't |
| `prohibited()` | That the field is left empty |
| `prohibited_if(column, value)`, `prohibited_unless(column, value)` | That it's left empty while another field holds a value, or unless it does |
| `prohibits(column)` | That another field is left empty while this one is filled |

A confirmation field is usually an [extra input](extra-inputs.md#confirm-a-value-typed-twice), so it can participate in validation without being stored.

## Add any other rule

When no field method expresses a constraint, pass a `laravel::validation::Rule` to `rule`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use laravel::validation::Rule;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).rule(Rule::uppercase())
# ; }
```

Such a rule supplies no browser constraint. Prefer the field method when one exists.

## Check what depends on the user or the record

Implement the resource’s `rules` method for checks that need the acting user or edited record. Create passes `None` as the record:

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

These typed `Rules<Order>` run alongside field rules and attach errors to their columns. Invalid column names or incompatible rule values fail compilation. Laravel for Rust rules convert with `Rule::from(...)`.

A resource rule targeting a column the form never writes stops boot. For a database-dependent decision about the write as a whole, use a [`before_save` hook](../resources/lifecycle-hooks.md).

## Word the messages

`validation_attribute` names the field in errors. Use `validation_message` with a `RuleKind` to replace a rule’s message; `:attribute` inserts that name. The form declares the status that its requirement reads:

```rust,standalone_crate
# use app::*;
use crate::models::Order;
use crate::models::OrderStatus;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .required_if(Order::status, OrderStatus::Shipped)
            .validation_attribute("ship date")
            .validation_message(
                RuleKind::Required,
                "A shipped order needs its :attribute.",
            ),
    ))
}
# fn main() {}
```

## Validate a field as the user leaves it

Add `live_validation()` to check a changed value when its field loses focus:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).required().max_length(32).unique().live_validation()
# ; }
```

The browser sends a [Precognition](https://laravel.com/docs/precognition) request to the form's store or update route. The server authorizes the request and validates the named field against the form's submit values, including uniqueness, without writing.

Requests are debounced and skip unchanged or already checked values. A successful response clears the field error. [Current-password](text-input.md#current_password) checks wait for submission so blur requests do not spend password guesses.

Enable this across the panel with `FormDefaults::new().live_validation()`, or opt one field out with `without_live_validation()`; see [The panel's form defaults](field-basics.md#the-panels-form-defaults). Resource forms, relation-manager forms and schema pages support it. Action modals validate on run. A user has a shared panel Precognition budget of 60 requests per minute.

## How errors show

Forms display server errors beside their associated controls and suppress browser validation bubbles. A failed save focuses the first failing field. [Tabs](tabs.md) count errors, while a [wizard](wizard.md) opens the first failing step. During submission the button keeps its focus and width, displays a spinner and blocks repeated submission.

## Troubleshooting



### The panel doesn't boot after adding a `regex`

An invalid Rust expression stops boot with the field name and expression:

```text
`sku` has an invalid regex `[A-Z`: regex parse error: …
```

Check brackets and string escaping. Write a digit class as `r"\d"` or `"\\d"` in Rust.

### The browser accepts a value the server refuses, or the other way round

Compare the Rust expression with JavaScript’s whole-value pattern match. Anchor the server expression and escape hyphens in character classes.

### A field with rules is never validated

Hidden-by-page, disabled and read-only fields are excluded from validation. [`dehydrated_when_hidden`](conditions.md#keep-a-hidden-fields-value) can retain a condition-hidden field. Resource rules do not bypass these exclusions.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [`TextInput`](text-input.md)
- How-to: [Show, hide and disable fields](conditions.md)
- Concept: [The life of a write](../core-concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
