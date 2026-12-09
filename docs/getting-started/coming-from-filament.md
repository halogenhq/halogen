---
title: Halogen for Filament developers
description: What carries over from Filament to Halogen and what changes, from typed columns and policies on every request to Inertia, React and earlier errors.
type: concept
related:
  - reference/filament-map
  - core-concepts/type-safety
  - core-concepts/authorization
  - core-concepts/frontend
  - project/alternatives
filament: Panel
---

If you know Filament, you know most of Halogen already. Its panels, resources, forms, tables, actions and widgets are Filament's ideas, under Filament 6's names. What changes is the language, and with it when mistakes surface: a field on a column that doesn't exist, a policy without a method, or an action listed on the wrong resource fails `cargo check` rather than a page load. This page walks through what carries over and what doesn't, with Shop's code beside Filament's habits. [Filament to Halogen](../reference/filament-map.md) holds the full name map.

## The same vocabulary, in Rust form

Halogen keeps Filament 6's name wherever the two share a concept, and never a name Filament deprecated, so `BadgeColumn` and `BooleanColumn` don't exist and a badge is `TextColumn::badge()`. Rust then decides how the names are written:

| In Filament | In Halogen | What changed |
|---|---|---|
| `TextInput::make('name')` | `TextInput::new(Product::name)` | Constructors are `new`, as in every Rust API, and take a typed column instead of a string. |
| A `ProductResource` class with static `form()` and `table()` | An `impl ProductResource` block under `#[halogen::resource(model = Product, policy = ProductPolicy)]` | The macro writes the resource's endpoints and its page props from the block. |
| `Select::make('customer_id')->relationship('customer', 'name')` | `Select::relationship(Order::customer_id, Customer::name)` | The key and the related column are both typed, so a column of the wrong model doesn't compile. |
| `protected static ?string $navigationGroup = 'Sales'` | `navigation_group = Department::Sales`, an enum that derives `halogen::HasLabel` | Groups are values of your own type. |
| An enum that implements `HasLabel`, `HasColor` and `HasIcon` | `#[derive(halogen::HasLabel, HasColor, HasIcon, HasOptions)]` with `#[color(Warning)]` and `#[icon(Clock)]` on each variant | The same contracts, derived. |
| An action with `->form([...])` and `->action(fn ...)` | A type that implements `Action<OrderResource>`, whose `Input` is a struct deriving `halogen::Input` | An action is a type, not a string, and its input is typed. |
| `->actions([...])`, `->bulkActions([...])` | `fn record_actions`, `fn toolbar_actions` | The lists are functions of the resource, typed by it. |
| `getEloquentQuery()` | `fn query(query, user)` | The scope receives the user and bounds every read and write. |
| `livewire(ListProducts::class)->callTableAction('ship', $order)` | `app.halogen().call_action::<OrderResource, MarkAsShipped>(key, ())` | Tests send HTTP requests, typed by the resource and the action. |
| `php artisan make:filament-resource` | `laravel make:halogen-resource` | Commands carry the package's name, `make:halogen-*` and `halogen:*`. |

Options read as Filament's in snake case: `max_length`, `hidden_on(Operation::Edit)`, `record_title_attribute`. Predicates start with `is_`, `has_`, `can_` or `should_`, opt-outs with `without_`, and nothing starts with `get_`.

## Columns are typed

`Product::name` isn't a string. `halogen::columns!(Product)` binds each column of the model to Halogen's builders with its Rust type, and each builder accepts only the columns it can show. A `Toggle` on a text column is a compile error, with the components that do fit:

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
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
error[E0277]: a boolean component can't show a column of type `std::string::String`
   |
   |         form.components((Toggle::new(Product::name),))
   |                          ----------- ^^^^^^^^^^^^^ this column isn't `bool`
   |
   = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

The same goes for options: `max_length` exists on a text input over a text column, and not over an `i32`. A renamed column breaks every builder that names it at compile time, and your editor completes column names. [What the compiler and the boot check catch](../core-concepts/type-safety.md) explains what the types cover and what they leave to the boot check.

## Policies on every request

A Filament resource without a policy method allows the operation, unless strict authorization is on. A Halogen resource calls its policy's `view_any`, `create`, `update` and `delete` directly, so a policy that lacks one doesn't compile, and the error lists the four. The policy is a Laravel for Rust policy, whose methods return a `bool` or an `Access` that denies with a reason the panel shows.

Other checks follow the same rule:

- A bulk delete asks `delete` of each selected record and skips the ones it denies, where Filament asks `deleteAny` once unless `authorizeIndividualRecords()` is set.
- An action has a required `authorize`, so no action exists without its check, and the server asks it again on every run, whatever the page showed.
- The list carries the abilities the policy grants on each row, so the browser never guesses which buttons to show.
- The panel's entry is a policy method that `Panel::new` takes, in place of `canAccessPanel()`. The one that `halogen:install` writes lets nobody in outside local development and tests.

[Authorization](../core-concepts/authorization.md) covers the order of the checks.

## A single-page app on Inertia and React

Filament renders on the server with Livewire. Halogen's builders produce a versioned JSON schema instead, which reaches the browser as Inertia props, and the panel's renderer draws it. Every page, the resources' lists and forms included, is a page of one Inertia app, so navigation never reloads the document, and the browser keeps form state, optimistic updates and history as an SPA does.

The renderer is a crate. `halogen-react` embeds the prebuilt React bundle, and the panel serves it from your binary, so a panel needs no Node and no frontend build. Some Filament habits change with it:

- **Conditions are data.** Where Filament's `visibleJs` runs JavaScript through `eval()`, a Halogen condition such as `visible_when(field(Product::featured).is_true())` is part of the schema, which the browser interprets and the server checks again. The panel keeps a strict Content Security Policy, with no `'unsafe-eval'`.
- **Custom components are typed on both sides.** A custom field's props are a Rust struct that ts-rs exports to TypeScript, so the server and the component read one definition. You write the component for the panel's renderer, in React, or as a custom element that every renderer hosts.
- **No asset publishing.** There's no `filament:assets`, no `filament:optimize` and no `filament:upgrade`: the bundle comes with the crate you compile against, and the panel refuses to boot with one built for another schema version.

[Renderers and the frontend](../core-concepts/frontend.md) explains the schema and the renderer.

## Mistakes surface earlier

Halogen catches mistakes in three places, the earliest first:

1. **The compiler**: a column of another model, a builder that doesn't fit its column's type, an action of a different resource, a policy without a method.
2. **The boot check**, as the app starts and in the `panel_boots` test that `halogen:install` writes: what types can't express, such as two resources on one slug, a relationship select whose model has no resource in the panel, or a create form that leaves out a column the table requires. It reports every problem at once.
3. **`halogen:doctor`**, against the database: a `unique()` field without a unique index, a sorted column without an index, a nullable column under a field that isn't optional.

A Filament panel finds most of these when someone opens the page.

## Tests through HTTP

A Filament test mounts a Livewire component. A Halogen test sends the request the browser would send, through the panel's routes, policies and database, with helpers typed by your resources: `app.halogen().edit::<ProductResource>(slug)`, `call_action::<OrderResource, MarkAsShipped>(number, ())`. The page assertions keep Filament's names in snake case, such as `assert_can_see_table_records` and `assert_notified`. `assert_resource_smoke` walks a whole resource for each role in one call. [Testing](../testing/index.md) covers the rest.

## Where Filament leads

Filament has years of production use, a large ecosystem of plugins and themes, and the PHP world's edit-and-reload loop, where Halogen asks for a compile. Halogen has one renderer, React; a component that must run under any renderer is a custom element. When a Filament plugin solves your problem today, that counts. [Halogen and its alternatives](../project/alternatives.md) compares the two in detail, with sources.

## Why it works this way

Halogen takes Filament's vocabulary because it's the best-known one for admin panels, and a Filament developer shouldn't relearn what a resource or an infolist is. It doesn't copy Filament's API, because PHP's strings and runtime checks are what Rust's types replace. The schema between server and browser exists so that the panel can be a real SPA, typed end to end from one Rust definition, rather than HTML rendered per request.

## See also

- Reference: [Filament to Halogen](../reference/filament-map.md), the full name map
- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)
- Tutorial: [Introduction](../tutorial/index.md), which builds Shop
- How-to: [Write an action](../actions/write-an-action.md)
