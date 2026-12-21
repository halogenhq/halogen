---
title: Halogen for Filament developers
description: Build a product resource with field pointers, assign its policy and follow an edit request through the panel.
type: explanation
related:
  - getting-started/quickstart
  - concepts/type-safety
  - reference/compile-errors
  - actions
filament: Resource
---

If you use Filament's `TextInput::make('name')`, look for `form.NewTextInput(&p.Name)` in Shop. The field still edits a product's name. The resource supplies `p`, a product whose field addresses tell Halogen which columns the form uses.

## Familiar concepts and typed declarations

A [panel](installation.md) is a package in `laravel.Options.Packages`. Its `Resources` method takes the resources to register. In this example, an admin can give a product a name and choose whether to feature it on the home page.

::include[../../../go/examples/shop/docs/getting-started/coming-from-filament/admin/products.go#getting-started/coming-from-filament/1]{meta='title="admin/products.go"'}

The form and table each receive a probe, a value used to identify fields. Halogen reads the product being edited when a user opens its page. During registration the probe gives the builder everything it needs to identify `Name`.

A toggle expects a `*bool`. If you pass `&p.Name` in place of `&p.Featured`, Go reports the [type mismatch](../reference/compile-errors.md#a-component-that-doesnt-fit-the-column). If you pass the name of a different model to the text input, both names can be strings. Halogen catches that mistake at boot when it looks for the pointer on the product probe.

| Filament concept | Where to look in Go |
|---|---|
| Resource class | A function returning `*halogen.Resource[models.Product, models.User]` |
| Relationship select | `Relationship(&p.Category, "name")` on the select bound to `&p.CategoryID` |
| Infolist | `entries.New` and the resource's `Infolist` method |
| Record action | A type with `Definition`, `Authorize` and `Handle`, passed to `action.NewRecordAction` |
| Plugin | A `halogen.Plugin[models.User]` registered with `Panel.Plugins` |

## Setters describe their arguments

A fixed value goes directly to the setter, as in `MaxLength(32)`. A flag takes no argument, as in `Required()`. A method starting with `Without` turns off a default.

| Argument | Example | When it applies |
|---|---|---|
| Operation | `HiddenOn(schema.OperationEdit)` | Editing a record |
| Expression | `VisibleWhen(form.Field(&p.Featured).IsTrue())` | The browser and server evaluate the form's values |
| Function | `DefaultFunc` | The server computes the default |
| Ability | `VisibleFor(policies.ViewProductCost)` | The server checks the user's access |
| Container size | `VisibleFrom(schema.ContainerSizeMD)` | A table column has enough room |

The operations, the container sizes and the other values that the wire carries are constants of package `schema`. Callbacks name the point in the operation when they run. A field's `AfterStateUpdated` responds to a change in form state. A resource's `BeforeSave` runs during the save. [Form expressions](../../forms/expressions.md) cover conditions you can evaluate without a server callback.

## Policies and scopes

Shop gives the whole team list access through `ViewAnyProducts`. Its `UpdateProduct` ability reserves edits for admins. In the example, a staff member can search for a product by name. A direct request for its Edit page returns `403`.

For a record outside the resource's query scope, the lookup returns `404` before the record ability runs. A tenant's scope also limits the records a user can reach. A bulk action checks authorization for the selected records individually.

Use `VisibleFor` to protect a value such as cost. A display condition like `VisibleWhen` answers a different question, such as whether a featured product needs an extra setting.

## Browser and extension work

Filament uses Livewire. Halogen sends Inertia pages to its renderer. On a product visit, Go prepares the schema and record values. The renderer uses those props to draw the form. Submitting it sends a request to the panel, where the server checks access and validates the input.

The React package embeds the browser bundle. For your own controls, build and register an asset module. The [shared schema](../../shared/schema.md) defines the wire format and supplies the renderer's generated types.

## Why it works this way

Go can check a pointer's type at the call site. Registration can check all the panel's resources together, including whether the category selector has a registered resource to supply its options. Only a request tells the policy which user wants to edit a particular product.

Test those decisions at the point where they take effect. Boot the resource with its related resources, then request the same Edit page as an admin and as a staff member. That checks the route even when staff never see an edit button.

## See also

- Tutorial: [Build your first resource](quickstart.md)
- How-to: [Write an action](../../actions/index.md#write-an-action)
- Testing: [Test forms](../../test-and-deploy/test-resources.md#forms)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
