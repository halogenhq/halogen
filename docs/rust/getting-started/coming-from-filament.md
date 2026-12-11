---
title: Halogen for Filament developers
description: Map familiar panel concepts to typed columns, resource capabilities, policies and Inertia pages.
type: explanation
related:
  - reference/filament-map
  - concepts/type-safety
  - concepts/authorization
  - tutorial
---

Halogen uses Filament's vocabulary for panels, resources, fields, columns and actions. The declaration mechanism follows Rust and Laravel for Rust. Familiar concepts help you find the right feature, but PHP method spelling doesn't establish a Rust API.

## Familiar concepts and typed declarations

| Filament concept | Halogen declaration |
|---|---|
| Panel | `Panel<User>` registered as an application provider |
| Resource | `#[halogen::resource]` over a model and policy |
| Field name | Typed column such as `Product::name` |
| Constructor | `new`, or a named constructor for a variant |
| Record action | A type implementing `Action<Resource>` |
| Infolist | Typed entries composed on a View page |
| Plugin | Server registration plus its browser assets where needed |

A field's model and value type remain available at the builder call. The compiler rejects a boolean control bound to text:

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((Toggle::new(Product::name),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),))
    }
}
# fn main() {}
```


The diagnostic identifies the incompatible column type. Fix the binding or choose a suitable control rather than casting a field name. Read the [Filament name map](../reference/filament-map.md) when translating a task.

## Setters describe their arguments

A fixed option uses its name, such as `max_length(32)`. A flag uses a no-argument setter, and an opt-out begins with `without_`. Variation uses one suffix per input kind:

| Form | Meaning |
|---|---|
| `hidden_on(Operation::Edit)` | A particular operation |
| `visible_when(expression)` | A serialized expression |
| `default_with(closure)` | Server computation |
| `visible_for(ability)` | Policy authorization |
| `visible_from(ContainerSize::Md)` | Container-size behaviour |

Lifecycle callbacks use names such as `before_save` and `after_state_updated`. Laravel validation names retain their validation meaning. Constructors beginning with `with_` construct a value; they aren't general setter aliases.

## Policies and scopes

Resource declarations require their policy methods. Missing checks aren't treated as permission. Actions require authorization, and bulk operations ask for each selected record rather than assuming one row's answer covers the selection.

Record queries apply tenant ownership and resource scope before record authorization. An unreachable record returns `404`. Field authorization removes values as well as controls; hiding a control with a display expression isn't the same access rule.

Your application owns roles and abilities. Shop's `Role::{Admin, Staff}` distinguishes catalog maintenance from order work without a separate panel permissions store.

## Browser and extension work

The panel is an Inertia application drawn by its renderer. PHP Filament's Blade and Livewire component lifecycle doesn't carry over to a Halogen page. Resource visits resolve server props, and later interactions send requests through the panel's routes.

The renderer crate embeds its browser bundle, so normal Rust declarations don't require building a frontend. A custom renderer component, theme or asset module does. Custom page props are declared on the server; browser implementation belongs to the shared frontend guides.

The neutral contract under `contract/v1` defines wire values. Core's TypeScript is generated from that contract rather than from Rust structs. The same wire can serve both backend editions.

## Why it works this way

Typed model columns move incompatible bindings into compilation. Boot checks then inspect registration and cross-feature combinations, while request checks use live users and values. That differs from string-based declaration checks during runtime.

Halogen borrows names to reduce conceptual translation, but follows native language conventions for mechanisms. It also accepts compilation and frontend-extension costs that a PHP team should weigh against Filament's ecosystem.

Use the tutorial to learn the complete workflow rather than translating a resource one method at a time. Test a denied request directly as well as checking the button the user sees.

## See also

- Tutorial: [Manage products and categories](../tutorial/products.md)
- Explanation: [Types and checks](../concepts/type-safety.md)
- How-to: [Write an action](../actions/write-an-action.md)
- Testing: [Test authorization](../testing/authorization.md)
