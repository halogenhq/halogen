---
title: Halogen for Filament developers
description: Map familiar panel concepts to typed columns, resource capabilities, policies and Inertia pages.
type: explanation
related:
  - reference/filament-map
  - concepts/type-safety
  - users-and-access/authorization
  - tutorial
---

If you reach for Filament's `TextInput::make('name')`, look for `TextInput::new(Product::name)` in a Halogen form. The column tells Rust which model owns the field and which values it accepts. Use the [Filament name map](../reference/filament-map.md) to find a concept, then check the Rust declaration.

## Familiar concepts and typed declarations

| In Filament | In a Laravel Rust application |
|---|---|
| Panel | Register a `Panel<User>` as a provider. |
| Resource | Name the model and policy on `#[halogen::resource]`. |
| Field | Pass a typed column to a form control. |
| Infolist | Compose entries for View. |
| Record action | Implement `Action<Resource>` on a type. |
| Plugin | Register server behavior and any browser assets on the panel. |

Compare the two uses of `Product::name` below. The resource imports `Form` and `Toggle` for editing and `Table` and `TextColumn` for the list. Only one binding can use a string.

::include[../../../rust/examples/shop/tests/compile_fail/getting_started/coming_from_filament/familiar_concepts_typed_declarations.rs#getting-started/coming-from-filament/1]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

Rust rejects the toggle because `String` doesn't implement `halogen::Boolean`. The table can display the same name as text. Import `TextInput` from `halogen::form` to edit the name, or bind the toggle to `Product::featured` to edit a flag.

## Setters describe their arguments

Use `TextInput::max_length(32)` for a fixed length. A flag such as `required()` takes no argument. A method starting with `without_` turns off a default. A name beginning with `with_` identifies a constructor.

| Example | When to use it |
|---|---|
| `hidden_on(Operation::Edit)` | Hide a field during a specific operation. |
| `visible_when(expression)` | Evaluate a condition in the browser and on the server. |
| `default_with(closure)` | Compute a default on the server. |
| `visible_for(ability)` | Check a policy ability. |
| `visible_from(ContainerSize::Md)` | Wait for enough room in the container. |

Callbacks describe when they run. A field responds to input with `after_state_updated`. A resource can run code in `before_save`. Laravel validation rules keep their own names, including `required_with`.

## Policies and scopes

Your application owns the roles. In Shop, both admins and staff can search the catalog. Only admins can edit it. A missing required policy method prevents the resource from compiling. Actions declare authorization too. Bulk operations check individual records.

Tenant ownership and the resource query scope determine whether the user can reach the record. A lookup outside that scope gives `404` before the record policy runs. Use [field authorization](../../users-and-access/authorization.md#policies-and-scopes) to protect a value such as cost. A display expression can hide a control while its value remains available.

## Browser and extension work

Filament uses Livewire and Blade. Halogen sends Inertia props on a visit. The renderer reads the schema and record, draws the form and sends a request when the user saves.

The renderer crate carries a built bundle. Ordinary Rust declarations use that bundle. Build your own browser assets for a custom component, theme or asset module. Declare custom page props on the server and implement their display in the renderer.

The JSON contract in `contract/v1` describes the values that every language's server sends. It also supplies the generated TypeScript types in core.

## Why it works this way

The compiler has enough information to reject the toggle while you're editing one resource. A [boot check](../reference/boot-errors.md) can see registrations across the whole panel. A request supplies the user and record a policy needs.

These checks come with a Rust build and a separate frontend build for browser extensions. When assessing a Filament workflow, try a complete task. Visit Edit as each role and send the save as the user who can't see the button.

## See also

- **Tutorial** [Manage products and categories](../tutorial/products.md)
- **Explanation** [Types and checks](../concepts/type-safety.md)
- **How-to** [Write an action](../../actions/index.md#write-an-action)
- **Testing** [Test authorization](../../test-and-deploy/test-resources.md#authorization)
