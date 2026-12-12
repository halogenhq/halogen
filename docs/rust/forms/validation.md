---
title: Validate input
description: Validate input before persistence and attach server errors to the fields users need to correct.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Validation
---

Validate input before it's written, and show each server error beside the field that the user corrects.

Before you start, declare the resource's [typed fields](field-basics.md). The [validation rule reference](validation-rules.md) lists every field method and its arguments.

## Add rules to a field

Put each requirement and constraint on the field that receives the value. This product form checks the name, a derived slug, the SKU's syntax and a price of zero or more. A refused save writes nothing. Decoding the column also refuses a value that the model's type can't hold. The browser's constraints guide entry, and the server decides what it accepts. The slug's pattern accepts Unicode letters, marks and digits, since the derivation keeps them.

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

## Require a value

`required()` requires a value on Create and Edit, and `required_on(Operation::Create)` on Create alone. A conditional requirement compares a typed value, checks whether another field is filled, or evaluates an expression. Requirements accumulate: any one that holds requires a value. Declare the field it reads in the same form. Input that is only whitespace is empty once trimmed.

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

## Check the text [#text-rules]

Choose text constraints from [Validation rules](validation-rules.md#text-rules): lengths, patterns, character classes, prefixes, suffixes, choices and formats. This category slug refuses the store's reserved paths. For a pattern that the browser checks too, anchor the Rust pattern to the whole value and use syntax that JavaScript's `v` flag accepts. Escape literal hyphens in character classes where needed.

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

## Keep a value unique

`unique()` checks the model's table on its connection and leaves out the edited record. `unique_where` narrows that query and keeps the edited record out. The example checks the names of the top-level categories and words its own error.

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

A form whose data is no model names the column it checks: `unique_in(Product::sku)` on a [schema page](../pages/schema-pages.md#choose-related-records-and-check-unique-values) or a [record page](../resources/record-pages.md#choose-related-records-check-unique-values-and-upload-files), with `unique_in_where` to narrow it. A record page's check leaves out its record when the column belongs to the record's model. For a value repeated among the items of one repeater or builder, use `distinct()` rather than a database check.

## Check a value against another table

`exists_in(Category::id)` requires a matching record and checks that the columns' types are compatible. `exists_in_where` narrows that lookup. For a relation that the user chooses, prefer a [relationship select](relationship-select.md), which also applies the related resource's query scope and listing policy.

## Compare with other fields

`same` and `different` compare with a typed field. `confirmed` reads a field named with the `_confirmation` suffix, usually an [extra input](extra-inputs.md). The prohibition rules require an empty field always, when another field equals a typed value, or while another field is filled. Numeric and date comparisons take the field they compare with.

## Add any other rule

Pass a `laravel::validation::Rule` to `rule` when the field has no method for it. The rule's own `message` sets its error. Such a rule adds no browser constraint, so prefer a field method where one exists. The example requires an uppercase SKU.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use laravel::validation::Rule;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).rule(Rule::uppercase())
# ; }
```

## Check what depends on the user or the record

Return typed `Rules<Model>` from the resource's `rules(user, record)`, which gets no record on Create. These rules join the fields' rules and never reach a field that the user can't write. A rule for a column that the form never writes stops the boot. Put a decision about the whole write in a [before-save hook](../resources/lifecycle-hooks.md).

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

## Word the messages

`validation_attribute` replaces the name that errors use. `validation_message(RuleKind, message)` replaces a known rule's text and expands placeholders such as `:attribute`. Word a message as the correction that the constraint asks for. The example names the shipment date and says why it's required.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

`live_validation()` checks a changed field as the user leaves it, with a Precognition request to the form's save route. The request authorizes and validates, unique checks included, and writes nothing. Its answer clears the errors that the user corrected, and an unchanged value isn't checked again. The current password is checked on submit alone. The panel's form defaults can turn live validation on, and a field can turn it off. Resource, relation manager, schema page and record page forms take it, and an action's modal validates when it runs. Each user has a budget of 60 such requests a minute across the panel.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).required().max_length(32).unique().live_validation()
# ; }
```

## How errors show

Server errors show beside their controls. A refused submit focuses the first invalid field, each tab counts its errors, and a wizard opens its first invalid step. The browser's own validation bubbles stay hidden. While the form submits, its button keeps its focus and width, shows progress and blocks a second submit.

## Troubleshooting

Check that the field takes part in the write before debugging its rule. A value that access or the field's state leaves out never reaches validation.

### An invalid pattern prevents boot

Correct the Rust pattern that the boot error names. Balance its brackets, and use a raw string where backslashes read more clearly.

```text
`sku` has an invalid regex `[A-Z`: regex parse error: …
```

### The browser accepts a value the server refuses, or the other way round

Compare whole-value matching and the character-class syntax of both engines. The browser uses JavaScript's `v` flag, and the pattern must be valid on the server too.

### A derived slug fails its own pattern

A slug derived from Café keeps its accented letter, which an `a-z` pattern refuses. Use the Unicode classes of the opening product form.

### A field with rules is never validated

Check the field's hiding on an operation, its disabling, its read-only access and its abilities. `dehydrated_when_hidden` keeps the values that an expression hides, and none of the others. A resource's rules follow the same boundaries.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
