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

Validate input before persistence and attach server errors to the fields users need to correct.

Before you start, declare the resource’s [typed fields](field-basics.md). The [validation-rule reference](validation-rules.md) lists field methods and arguments.

## Add rules to a field

Put requirements and constraints on the field receiving each value. This product form checks names, a derived slug, SKU syntax and a nonnegative price. Validation failure writes nothing. Column decoding also rejects values incompatible with the model’s type. Browser constraints guide entry, while the server decides acceptance. The slug pattern accepts Unicode letters, marks and digits because the derivation preserves them.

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

Use `required()` for both Create and Edit or `required_on(Operation::Create)` for creation alone. Conditional requirements can compare a typed value, inspect presence or evaluate an expression. Requirements accumulate; any matching one requires a value. Declare the referenced field in the same form. Whitespace-only trimmed input is empty.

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

Choose text constraints from [Validation rules](validation-rules.md#text-rules): length, patterns, character classes, prefixes, suffixes, choices and formats. This category slug rejects reserved store paths. For patterns shared with browser validation, anchor the Rust pattern to the whole value and use syntax supported by JavaScript’s `v` flag. Escape literal hyphens in character classes where needed.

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

`unique()` checks the model’s connection and table while excluding the edited record. `unique_where` narrows that query without removing the exclusion. The example checks top-level category names and gives a field-specific error. Use `distinct()` for repeated values among sibling repeater items or builder blocks instead of a database uniqueness rule.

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

## Check a value against another table

`exists_in(Category::id)` requires a matching record and checks column compatibility. `exists_in_where` restricts that lookup. For a user-selectable relation, prefer [relationship choices](relationship-select.md), which also apply the related resource’s scope and listing policy.

## Compare with other fields

`same` and `different` compare typed field references. `confirmed` uses a member named with the `_confirmation` suffix, usually an [extra input](extra-inputs.md). Prohibition rules require an empty field unconditionally, under a typed equality or while another field is filled. Numeric and date comparisons belong to their field references.

## Add any other rule

Pass a `laravel::validation::Rule` to `rule` when the field has no matching method. Its own `message` configures errors. An arbitrary rule adds no browser constraint, so prefer a field method where one exists. The example requires an uppercase SKU without inventing another field option.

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

Return typed `Rules<Model>` from the resource’s `rules(user, record)` method. Create passes no record. These rules join field rules rather than bypassing field exclusions. A rule for a column the form never writes stops boot. Put whole-write database decisions in a [before-save hook](../resources/lifecycle-hooks.md).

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

`validation_attribute` replaces the name used in errors. `validation_message(RuleKind, message)` replaces a known rule’s text and expands placeholders such as `:attribute`. Give messages a corrective action tied to the constraint. The example names the shipment date and explains why it is required.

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

Enable `live_validation()` to check a changed field on blur through a Precognition request to the store or update route. The request authorizes and validates without writing, including uniqueness checks. Responses clear corrected errors and avoid rechecking unchanged values. Current-password checks run only on submit. Panel defaults can enable live validation and individual fields can opt out. Resource, relation-manager and schema-page forms support it; action modals validate on execution. Each user shares a budget of 60 requests per minute across the panel.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).required().max_length(32).unique().live_validation()
# ; }
```

## How errors show

Server errors appear beside controls. A failed submit focuses the first invalid field, tabs count their errors and a wizard opens the first invalid step. Browser validation bubbles remain hidden. During submission, the button retains its focus and width, shows progress and blocks duplicate submission.

## Troubleshooting

Check field participation before debugging a rule. A value excluded by access or field state does not reach validation.

### An invalid pattern prevents boot

Correct the invalid Rust expression named by the boot error. Balance brackets and use a raw string when backslashes are easier to read that way.

```text
`sku` has an invalid regex `[A-Z`: regex parse error: …
```

### The browser accepts a value the server refuses, or the other way round

Compare whole-value matching and character-class syntax in both engines. The browser uses JavaScript’s `v` flag; server regex syntax must also remain valid.

### A derived slug fails its own pattern

A slug derived from Café retains its accented letter. An `a-z` pattern rejects it; use the Unicode classes in the opening product form.

### A field with rules is never validated

Check operation hiding, disabling, read-only access and field abilities. `dehydrated_when_hidden` retains expression-hidden values only; it does not bypass the other exclusions. Resource rules obey the same boundaries.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
