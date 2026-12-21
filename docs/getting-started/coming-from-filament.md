---
title: Coming from Filament
description: Map a Filament resource to a typed model, a policy and an Inertia page, then compare the work involved in moving a workflow.
type: explanation
related:
  - getting-started/how-it-works
  - getting-started/tutorial
  - reference/filament-map
  - forms/setters
  - users-and-access/authorization
---

Start with a resource you know. In Shop, staff need the catalog to pack orders, but only admins can feature a product on the storefront. The product model tells the form what it can store. The policy tells it who can save.

## Familiar concepts and typed declarations

[Filament 6](https://github.com/filamentphp/filament/blob/6.x/docs/01-introduction/01-overview.md) builds its interface with PHP and Livewire. Halogen sends a schema and record values through Inertia. The browser renderer draws the form, and Laravel handles the request when you save.

| Filament concept | Where to start |
|---|---|
| Panel | :rust[Register `Panel<User>` as a provider.]:go[Register `admin.Panel()` in `Packages`.] |
| Resource | :rust[Name the model and policy on `#[halogen::resource]`.]:go[Return a resource from `panels.NewResource[models.Product]()` and set `Policy`.] |
| Field | Use :rust[a typed model column]:go[a pointer to a probe field]. |
| Relationship select | :rust[`Select::relationship(Product::category_id, Category::name)`]:go[`form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name")`] stores the key and shows a name. |
| Infolist | Compose entries for the [View page](../infolists/index.md). |
| Record action | :rust[Implement `Action<OrderResource>`.]:go[Implement `Definition`, `Authorize` and `Handle` and pass the value to `action.NewRecordAction`.] |
| Plugin | Register [server behavior and assets](../extending/build-a-plugin.md) with :rust[`plugin`]:go[`Plugins`]. |

Use the [Filament name map](../rust/reference/filament-map.md) to find another component.

:::rust
A toggle needs a boolean column. Try binding the featured switch to the product name.
:::

:::go
Check the pointers in the product form. The name goes to a text input and the featured flag goes to the toggle.
:::

::include[../../rust/examples/shop/tests/compile_fail/getting_started/coming_from_filament/familiar_concepts_typed_declarations.rs#getting-started/coming-from-filament/1]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/getting-started/coming-from-filament/admin/products.go#getting-started/coming-from-filament/1]{meta='title="admin/products.go"'}

:::rust
```text
error[E0277]: a boolean component can't show a column of type `std::string::String`
```

Use `Toggle::new(Product::featured)` and `TextInput::new(Product::name)`. Keep the other required fields on Create.
:::

:::go
Passing `&p.Name` to `form.NewToggle` fails to compile because the constructor expects `*bool`. A different model's name can have the right type for a text input. Registration checks which probe owns the pointer.
:::

## Setters describe their arguments

Use the [setter grammar](../forms/setters.md) to choose where a condition runs. For example, hide a create-only field with :rust[`hidden_on(Operation::Edit)`]:go[`HiddenOn(schema.OperationEdit)`]. Show details when a product is featured with :rust[`visible_when`]:go[`VisibleWhen`]. Both the browser and server evaluate that expression.

Use :rust[`default_with`]:go[`DefaultFunc`] for a server-computed default, :rust[`visible_for`]:go[`VisibleFor`] to protect cost with an ability and :rust[`visible_from`]:go[`VisibleFrom`] to show a column when there's room. Only the ability checks access.

Callbacks name a moment in the workflow. :rust[`after_state_updated`]:go[`AfterStateUpdated`] responds to a field change. :rust[`before_save`]:go[`BeforeSave`] checks the record during a save.

## Policies and scopes

Let both roles browse products and reserve updates for admins. Try the same Edit URL as each role. An accessible product can return `403` to staff. An out-of-scope product returns `404` before the record policy runs. A bulk action checks the selected records individually.

## Choosing Halogen [#alternatives]

Try one workflow before moving the panel. [Build the catalog](tutorial.md), filter the list and return from a record. Check the staff response for protected values. Test search on your target database. Switch languages and inspect labels, errors and save feedback. Budget for [translating your own labels](../panels/languages.md). Then build the binary and account for public files, storage and workers.

If your team depends on Blade components or a [Filament plugin](https://filamentphp.com/plugins), check what you'd need to replace. Halogen embeds the renderer. A custom browser control needs an [asset module](../extending/custom-components.md). Decide whether the workflow needs that control or fits a built-in action.

:::rust
When comparing [laravel-rust-admin](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/), [navis](https://docs.rs/navis) or [larakit](https://docs.rs/larakit), check the dependency versions and how each uses your existing models and policies.
:::

:::go
When comparing [GoAdmin](https://github.com/GoAdminGroup/go-admin/tree/master/adapter) or [QOR5 Admin](https://github.com/qor5/admin), check the adapters and dependencies against your sessions, models and policies.
:::
