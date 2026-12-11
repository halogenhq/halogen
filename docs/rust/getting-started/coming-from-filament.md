---
title: Halogen for Filament developers
description: Carry Filament concepts into Rust with typed columns, explicit policy contracts, Inertia pages and a renderer supplied by a crate.
type: explanation
related:
  - reference/filament-map
  - concepts/type-safety
  - concepts/authorization
  - concepts/schema-and-renderers
  - getting-started/alternatives
---

Halogen uses Filament 6's names for shared admin-panel concepts, including resources, fields, columns and actions. The declarations are Rust builders over typed model columns. If you already build Filament panels, the main differences are the types, the authorization contracts and the renderer.

## Familiar concepts in Rust form

A resource describes a model's form, table and pages. Actions express operations on its records; widgets contribute dashboard content. These concepts have Rust declarations:

| Filament declaration | Halogen declaration |
|---|---|
| `TextInput::make('name')` | `TextInput::new(Product::name)` |
| Resource class with `form()` and `table()` | `#[halogen::resource]` on an `impl ProductResource` block |
| `Select::make('customer_id')->relationship('customer', 'name')` | `Select::relationship(Order::customer_id, Customer::name)` |
| Navigation group string or enum | `navigation_group = Department::Sales` |
| Enum implementations for labels, colors and icons | Derives such as `halogen::HasLabel`, `HasColor`, `HasIcon` and `HasOptions` |
| Action callback and form schema | A type implementing `Action<OrderResource>` with a typed `Input` |
| `recordActions()` and `toolbarActions()` | Resource functions `record_actions` and `toolbar_actions` |
| `getEloquentQuery()` | Resource function `query(query, user)` |
| `make:filament-resource` | `make:halogen-resource` |

Constructors use `new`; options use snake case, such as `max_length` and `hidden_on(Operation::Edit)`. The [Filament to Halogen](../reference/filament-map.md) reference maps the remaining names.

## Typed model columns

Laravel for Rust's `#[model]` attribute declares a typed constant for each column, such as `Product::name`. Halogen's builders take those columns for any model, with nothing else to declare. A column carries its model and value type, and the compiler rejects a component whose accepted type doesn't match:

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

```text
error[E0277]: a boolean component can't show a column of type `String`
   |
   |         form.components((Toggle::new(Product::name),))
   |                          ----------- ^^^^^^^^^^^^^ this column isn't `bool`
   |
   = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

Options also depend on the column's type. `max_length` is available for a text input over text, but not for one over an integer. Renaming a model column breaks the declarations that still refer to its old name. [What the compiler and the boot check catch](../concepts/type-safety.md) describes the boundary between type checks and configuration checks.

## Explicit authorization contracts

A Halogen resource calls its policy's `view_any`, `create`, `update` and `delete` methods directly. Omitting a required method fails compilation. Each method returns a boolean or Laravel for Rust's `Access`, which can carry a denial reason.

Filament's resource authorization permits a missing policy or method unless strict authorization is enabled. Its bulk deletion uses `deleteAny` unless individual authorization is requested. Halogen's bulk deletion checks each selected record's `delete` ability and skips denied records.

Custom actions require an `authorize` implementation. The server calls it when the action runs, and each page supplies action states for the renderer's buttons. A button's visibility doesn't replace authorization on the request.

Panel entry is a separate policy method passed to `Panel::new`. The installer's default closes the panel outside local development and tests. [Authorization](../concepts/authorization.md) explains the checks and query scopes that determine which records a user can reach.

## Inertia pages and a renderer

Filament's pages use Livewire. Halogen sends a versioned schema through Inertia props, and a renderer draws the page. Inertia visits handle navigation between panel pages within one browser application.

The `halogen-react` crate embeds the prebuilt React renderer. Your binary serves its scripts and styles. You need a frontend build when you add a theme or components of your own.

Conditions such as `visible_when(field(Product::featured).is_true())` are schema data evaluated in the browser and checked on the server. Custom component props start as Rust structs and can be exported to TypeScript. Components can target the panel's renderer or use custom elements that every renderer hosts.

The boot check rejects a renderer built for an incompatible schema version. [Renderers and the frontend](../concepts/schema-and-renderers.md) describes the division between Rust, shared browser logic and the renderer.

## Compile, boot and request checks

A wrong column type, an action tied to another resource or a missing policy method fails compilation. Configuration problems that types can't express are checked at boot: duplicate resource slugs, missing relationship resources and required columns omitted from create forms. The generated `panel_boots` test runs these checks too.

`halogen:doctor` compares declarations against the database. It reports problems such as missing unique indexes and nullable columns represented by non-optional model fields. Runtime checks still decide whether a particular request is authorized and its submitted values are valid.

Tests send HTTP requests through the panel's routes. Helpers keep familiar assertion names in snake case, including `assert_can_see_table_records` and `assert_notified`. `assert_resource_smoke` walks a resource's pages and writes for a role. [Testing](../testing/index.md) covers these helpers.

## Ecosystem and development costs

Filament offers a PHP plugin and theme ecosystem and an edit-and-reload workflow. Halogen requires Rust compilation and ships one renderer, React. A Filament plugin that meets your needs is a reason to weigh the ecosystems before porting. [Halogen and its alternatives](alternatives.md) discusses the trade-offs.

## Why it works this way

Shared vocabulary makes existing panel knowledge useful. Typed columns and action types let the Rust compiler check relationships that string declarations leave until runtime. The schema separates those declarations from rendering, while policies and validation stay on the server.

That separation gives you Inertia navigation and a renderer supplied by a crate. It also makes the Rust build and the renderer's schema contract part of the development workflow.

## See also

- Tutorial: [Introduction](../tutorial/index.md)
- How-to: [Write an action](../actions/write-an-action.md)
- Concept: [The schema](../concepts/schema-and-renderers.md)
