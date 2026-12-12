---
title: Types, boot checks and request checks
description: Locate configuration failures in the Go compiler, the panel's Register or request handling, with the real error of each.
type: explanation
related:
  - reference/boot-errors
  - concepts/request-lifecycle
  - concepts/authorization
  - testing/smoke-tests
prerequisites:
  - concepts
---

Halogen checks a field's Go type when your code compiles, the declaration's columns and combinations when the panel registers, and live input on every request. Knowing which layer owns a guarantee tells you whether to fix the declaration or the request responsible for a failure.

## Typed columns

A resource hands its form and table functions a probe, a zero value of its model, and each builder takes a pointer to one of the probe's fields. The builders' constructors are generic over the field's type, so the compiler sees what each field holds. Stock takes a numeric bound, while a toggle takes the boolean featured flag:

::include[../../../go/examples/shop/docs/concepts/type-safety/admin/products.go#concepts/type-safety/1]{meta='title="admin/products.go"'}

`form.NewTextInput` takes a field of text or a number, `form.NewTextarea` one of text, `form.NewToggle` and `form.NewCheckbox` a `bool`, and `form.NewDateTimePicker` a time or a date; the field of a nullable text, number or time column, such as a `*string`, fits the same constructors. Renaming a model's field makes the compiler report every builder that named it.

The panel resolves each pointer to its column when it registers, through Laravel for Go's reading of the model's fields, `db.Fields`, which honours `db:"…"` tags. A pointer to a field of another value, such as another model's, compiles and fails at that point.

## What the compiler catches

A toggle can't take a product's name, a `string`. `form.NewToggle(&p.Name)` doesn't compile:

```text
cannot use &p.Name (value of type *string) as *bool value in argument to form.NewToggle
```

A constructor that takes several types names the ones it accepts. `form.NewTextarea(&p.Stock)` over the `int` stock gives:

```text
int does not satisfy form.Text (int missing in ~string | *string)
```

Resource hooks are methods of the resource, with typed signatures. A typo such as `products.BeforeSafe(...)` can't become an unused function that appears to work:

```text
products.BeforeSafe undefined (type *halogen.Resource[models.Product, models.User] has no field or method BeforeSafe)
```

A hook that leaves out the context, or takes another model's record, fails against `BeforeSave`'s `func(ctx context.Context, record *M) error` the same way. A resource's `Policy` holds its abilities as functions over its own model, so an ability written for categories doesn't compile as a product's:

```text
cannot use func(*models.Category) auth.Ability[models.User] {…} (value of type func(*models.Category) "go.laravel.com/auth".Ability[models.User]) as func(record *models.Product) "go.laravel.com/auth".Ability[models.User] value in struct literal
```

## What the boot check catches

Two valid resources can still choose the same slug. A `TextInput` takes text and numbers alike, and its setters' types don't depend on its field's, so `MinValue` compiles on a text field too. Each builder records the problems it finds, and the panel's `Register` returns every panel's and resource's problems joined with `errors.Join`, so the application refuses to start and names each one. `laravel.New` returns, for Shop with a second products resource and a stock bound on the name:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has two resources with the slug products: give one another with Slug
halogen: the admin panel's products resource: its form: the form's component 1: the name field is text, which MinValue, MaxValue and Step can't bound: use MinLength and MaxLength
```

Boot also checks the panel's ID and each resource's slug in kebab case, a renderer and an access ability on the panel, a table on each resource, fields that are columns of the resource's model, two fields on one column, a form field named `version` beside the version check, and in a panel with tenants a user type that implements `halogen.HasTenants[T]` and each resource's tenant ownership. A pointer to a field of another value reports:

```text
a field of type string isn't a column of Product: pass a pointer to one of its columns' fields, such as &p.Name
```

Shop's tests build the application as `laraveltest.New` does, which fails the test with the joined report, so any test exercises these checks. This one does nothing else:

::include[../../../go/examples/shop/docs/concepts/type-safety/tests/panel_test.go#concepts/type-safety/8]{meta='title="tests/panel_test.go"'}

A declaration that boots doesn't prove that a production migration ran. Run your application's migrations before you trust a deployed panel's reads.

## What a request checks

| Input or condition | Failure behaviour |
|---|---|
| Record key and resource scope | `404` for unreachable records; a danger toast and no write on a save |
| User's policy ability | The denial's status and message; a danger toast and no write on a save |
| Field value and validation rules | Field errors; no write |
| Submitted record version | The conflict flash instead of overwriting a newer version |
| List query | Only the table's sortable and searchable columns, its filters, its tabs and its page sizes participate |

A list's page size is one of the sizes that its table's `Paginated` names, 10, 25, 50 and 100 unless it names others; any other `per_page` reads the table's default size, the first one or the one that `DefaultPaginationPageOption` names. A filter that the table doesn't declare is left out of the query, and a `tab` that names none of its tabs opens its default tab. These are bounded query choices, rather than proof that an arbitrary query is inexpensive.

A valid panel can still receive a stale version or meet revoked access. Tests need those cases as well as a boot check.

## Why it works this way

Go's generics put a field's type where a builder uses it: the constructor's type parameter is the field's, so a field of the wrong kind fails to compile. Go's types don't carry a field's column or its database name, and a setter can't require more of the field than its constructor did, so the panel reads the columns from the model's fields when it registers, through the framework's own reading of the model, and checks there what each setter needs. Filament's string declarations leave both classes of error until a request.

Boot can inspect the registered panel as a whole. Request checks then use the user, the database and the submitted values that neither compilation nor boot can predict. The Rust edition checks some of Go's boot checks in its compiler, such as a numeric bound on a text column, and Go reports them before the application serves a request.

The cost is a check that runs at start rather than in the editor, which a test that builds the application brings back into `go test`. A boot that succeeds prevents an invalid declaration; it doesn't establish that a policy allows the right people. Test policy outcomes separately.

## See also

- Explanation: [How a panel handles a request](request-lifecycle.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- How-to: [Develop and check this edition](../reference/contributing.md)
