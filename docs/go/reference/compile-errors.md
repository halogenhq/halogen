---
title: Compiler diagnostics
description: Match a field, model, policy, action or slug diagnostic to the declaration that needs changing.
type: reference
related:
  - getting-started/how-it-works
  - getting-started/tutorial
  - actions
  - forms/toggle
prerequisites:
  - getting-started/how-it-works
---

Run `go build ./...` to check the types in your builders, then a test that boots the panel. Go tells a `*bool` from a `*string`, but only the panel knows which product you took the pointer from.

[Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety) explains when each check runs. The messages below come from compiling a field or starting a panel with Shop's user type. `Panel.Register` joins the problems it finds, so several messages may arrive together.

## Common compile errors

### A resource over a struct that isn't a model

A draft with a name and no ID can be a type argument to `panels.NewResource`. At boot, Halogen asks Laravel Go for its key. For a `Draft` declared in package `main`, the diagnostic reads:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's drafts resource: model: a model's key is its ID field, but main.Draft has no ID field
```

Give the model an `ID` field of the key's type. To edit a product, pass `models.Product` as the type argument.

### A component that doesn't fit the column

Giving `form.NewToggle` a product's name fails to compile:

```text
cannot use &p.Name (value of type *string) as *bool value in argument to form.NewToggle
```

Use `form.NewTextInput(&p.Name)` for the name. In Shop's product form, the [toggle](../../forms/toggle.md) edits a boolean flag.

::include[../../../go/examples/shop/admin/products.go#reference/compile-errors/2]{meta='title="admin/products.go"'}

### A policy without a method

Go checks the type of each function you give `halogen.Policy[models.Product, models.User]`. A function you leave out is `nil`, and the resource checks for missing abilities at boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its policy leaves out Delete: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in
```

Set `Delete: policies.DeleteProduct` in Shop. Set all four required abilities, `ViewAny`, `Create`, `Update` and `Delete`. Set `View` when reading a record needs its own rule; without it, the resource asks `Update`. [Authorize a resource](../../users-and-access/authorization.md) lists where each ability is checked.

### An action of another resource

`action.NewRecordAction(MarkAsShipped{})` builds Shop's shipping action. Placing it first in the products resource's `RecordActions` fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its record action 1: the mark-as-shipped action runs on the records of models.Order, not the resource's models.Product
```

Register the action on `Orders()`. For an operation on products, define, authorize and handle an action for `models.Product`.

### A column of another model

A customer's name and a product's name are both a `*string`. When the products form uses `&customer.Name`, registration can't find the pointer on its product probe:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: a field of type string isn't a column of Product: pass a pointer to one of its columns' fields, such as &p.Name
```

Take `&p.Name` from the form function's `p *models.Product` argument. For a related value, name the relationship on that same probe. The [product example](../../getting-started/coming-from-filament.md#familiar-concepts-and-typed-declarations) binds `&p.CategoryID` and labels the choices with `Relationship(&p.Category, "name")`.

## Slug spelling

Go accepts any string in `Resource.Slug`, and Halogen checks its spelling when the resource boots:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's shop_products resource: its slug "shop_products" isn't in kebab case: set one with Slug, such as "shop-products"
```

Keep the default `products` or choose `Slug("shop-products")`, in lowercase ASCII letters and digits with single dashes between words. The same check covers the slugs of pages, dashboards and clusters, as [the boot diagnostic](boot-resources.md#slug-spelling) shows.

## See also

- Tutorial: [Build your first resource](../../getting-started/tutorial.md#quickstart)
- How-to: [Write an action](../../actions/index.md#write-an-action)
- Reference: [Resource, relationship and tenancy boot errors](boot-resources.md)
- Testing: [Test forms](../testing/forms.md)
