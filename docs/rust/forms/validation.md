---
title: Validate input
description: Validate forms with field rules and typed resource rules, customize server messages, and check changed fields before submission.
type: how-to
related:
  - forms/field-basics
  - forms/conditions
  - forms/text-input
  - concepts/writes
  - testing/forms
prerequisites:
  - forms
filament: Validation
---

Refuse invalid input before a record is written, and show the server's errors under the controls they concern.

Before you start: [Field basics](field-basics.md) explains how to set up a field in a resource's form.

## Add rules to a field

Put each constraint on the field that receives the value:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

/// What `Derive::Slug` writes: lowercase letters, marks and digits of any script,
/// between single dashes.
const SLUG: &str =
    r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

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
                .regex(SLUG)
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

Laravel for Rust's validator runs these rules when the form is saved. A failed validation writes nothing and sends the errors back to the form. Halogen also decodes each value as its column's Rust type, so text such as `"abc"` never reaches a price column.

The slug's pattern accepts what [`Derive::Slug`](transforming-values.md#fill-a-field-from-others) writes from any name. That derivation keeps letters of every script, so "Café Crème" fills the slug with `café-crème`. A pattern of `a-z` alone would refuse the slug the form wrote for the user.

The schema carries the constraints a browser understands: requirements, length limits, patterns, numeric bounds and input kinds. They guide keyboard entry and assistive technology, and the server still decides what it accepts.

## Require a value

`required()` applies on Create and Edit, and `required_on(Operation::Create)` on Create alone. [Trimming](text-input.md#trim) makes text of only whitespace count as empty.

| Rule | Requires the field while |
|---|---|
| `required_if(Order::status, OrderStatus::Shipped)` | the other field holds the value, typed by its column |
| `required_unless(Order::status, OrderStatus::Pending)` | the other field doesn't hold the value |
| `required_with(Customer::phone)` | the other field has a value |
| `required_without(Customer::email)` | the other field has none |
| `required_if_accepted(Product::featured)` | the other field, a `bool`, is on |
| `required_when(expression)` | the [expression](conditions.md#require-a-field-while-an-expression-holds) holds |

A conditional rule reads another field of the same form. A shipped order needs its ship date:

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

Requirements add up: a value is required as soon as one of them matches.

## Check the text [#text-rules]

These rules apply to text columns in a `TextInput`, a `Textarea` or a `MarkdownEditor`:

| Rule | Checks |
|---|---|
| `max_length(n)`, `min_length(n)`, `length(n)` | The number of characters. `min_length` and `length` check only a value that's given. |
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

[`TextInput`](text-input.md#kinds-of-input) adds email, telephone and URL validation through its input kinds. Numeric fields have bounds, multiples and comparisons, and [`DateTimePicker`](date-time-picker.md) has date constraints.

Text rules also keep a slug away from the store's reserved paths. This category's slug is typed by hand, so its pattern allows ASCII alone:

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

An invalid Rust regular expression stops the boot. In the browser, the pattern runs with JavaScript's `v` flag and matches the whole value. Anchor the server's expression with `^` and `$` so that both match alike, and escape a hyphen at the end of a class, as in `[a-z\-]`. Unicode classes such as `\p{Ll}` work on both sides.

## Keep a value unique

`unique()` checks the model's connection and table and leaves the edited record out. `unique_where` narrows Laravel for Rust's `Unique` query and keeps that exclusion:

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

Inside the items of a [`Repeater`](repeater.md) or the blocks of a builder, `distinct()` refuses a value that a sibling item already holds.

## Check a value against another table

`exists_in(Category::id)` requires a matching row, and the compiler checks that the columns fit together. `exists_in_where(Category::id, |rule| rule.filter(Category::parent_id.is_null()))` narrows the lookup.

To choose a related record, use a [relationship select](relationship-select.md). It offers and validates the records within the related resource's scope.

## Compare with other fields

These rules compare the values a form submits, through typed columns:

| Rule | Checks |
|---|---|
| `confirmed()` | That the field named after this one with `_confirmation` holds the same value, as `password_confirmation` for `password` |
| `same(column)`, `different(column)` | That the value equals another field's, or doesn't |
| `prohibited()` | That the field is left empty |
| `prohibited_if(column, value)`, `prohibited_unless(column, value)` | That it's left empty while another field holds a value, or unless it does |
| `prohibits(column)` | That another field is left empty while this one is filled |

A confirmation field is usually an [extra input](extra-inputs.md#confirm-a-value-typed-twice), which takes part in validation without being stored.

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

Such a rule gives the browser no constraint, so prefer the field's method when there is one.

## Check what depends on the user or the record

Implement the resource's `rules` for checks that need the acting user or the edited record. Create passes `None` as the record:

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

The typed `Rules<Order>` run beside the field rules and attach their errors to their columns. A wrong column name or a rule value of another type fails to compile. A Laravel for Rust rule converts with `Rule::from(...)`.

A resource rule on a column that the form never writes stops the boot. For a decision about the whole write that needs the database, use a [`before_save` hook](../resources/lifecycle-hooks.md).

## Word the messages

`validation_attribute` names the field in its errors. `validation_message` with a `RuleKind` replaces one rule's message, in which `:attribute` stands for that name. The form declares the status that the requirement reads:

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

Add `live_validation()` to check a changed value when its field loses the focus:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).required().max_length(32).unique().live_validation()
# ; }
```

The browser sends a [Precognition](https://laravel.com/docs/precognition) request to the form's store or update route. The server authorizes it and validates the named field against the form's values, uniqueness included, without writing anything.

The requests are debounced and skip a value that's unchanged or already checked. A successful answer clears the field's error. A [current password](text-input.md#current_password) is checked on submit alone, so leaving the field doesn't spend a password guess.

`FormDefaults::new().live_validation()` turns it on across the panel, and `without_live_validation()` turns it off for one field; see [The panel's form defaults](field-basics.md#the-panels-form-defaults). Resource forms, relation managers' forms and schema pages validate live. Action modals validate when they run. Each user has one budget of 60 Precognition requests per minute across the panel.

## How errors show

A form shows the server's errors beside their controls, and the browser's own validation bubbles stay hidden. A failed save moves the focus to the first failing field. [Tabs](../layouts/tabs.md) count their errors, and a [wizard](../layouts/wizard.md) opens its first failing step. While a submit runs, its button keeps its focus and width, shows a spinner and refuses a second submit.

## Troubleshooting

### The panel doesn't boot after adding a `regex`

An invalid Rust expression stops the boot, naming the field and the expression:

```text
`sku` has an invalid regex `[A-Z`: regex parse error: …
```

Check the brackets and the string's escapes. Write a digit class as `r"\d"` or `"\\d"` in Rust.

### The browser accepts a value the server refuses, or the other way round

Compare the Rust expression with JavaScript's match of the whole value. Anchor the server's expression and escape the hyphens in character classes.

### A derived slug fails its own pattern

`Derive::Slug` keeps accented and non-Latin letters, so a pattern of `a-z` refuses the slug of "Café". Use a pattern of Unicode classes, as the products' slug does in [Add rules to a field](#add-rules-to-a-field).

### A field with rules is never validated

Fields hidden on the page, disabled or read-only aren't validated. [`dehydrated_when_hidden`](conditions.md#keep-a-hidden-fields-value) keeps the value of a field that an expression hides. A resource's rules don't reach past these exclusions.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [`TextInput`](text-input.md)
- How-to: [Show, hide and disable fields](conditions.md)
- Concept: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
