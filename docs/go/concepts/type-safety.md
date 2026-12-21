---
title: Types, boot checks and request checks
description: Locate configuration failures in the Go compiler, the panel's Register or request handling, with the real error of each.
type: explanation
related:
  - reference/boot-errors
  - concepts/request-lifecycle
  - users-and-access/authorization
  - test-and-deploy/set-up-tests
prerequisites:
  - concepts
---

Halogen checks your declarations in three places. The Go compiler checks each field's type, the panel's `Register` checks the columns and how the setters combine, and every request checks the live input. Knowing which layer owns a guarantee tells you whether a failure needs a fix in the declaration or comes from the request.

## Typed columns

A resource passes its form and table functions a probe, a zero value of its model, and each builder takes a pointer to one of the probe's fields. Each constructor is generic over that field's type, so the compiler knows what the field holds. The stock takes a numeric bound, while a toggle takes the boolean featured flag:

::include[../../../go/examples/shop/docs/concepts/type-safety/admin/products.go#concepts/type-safety/1]{meta='title="admin/products.go"'}

`form.NewTextInput` takes a text or a number field, `form.NewTextarea` a text field, `form.NewToggle` and `form.NewCheckbox` a `bool`, and `form.NewDateTimePicker` a time or a date. A nullable column's field, such as a `*string`, fits the same constructors as its value. When you rename a model's field, the compiler reports every builder that names it.

When the panel registers, it resolves each pointer to its column through `db.Fields`, Laravel Go's own reading of a model's fields, which honors `db:"…"` tags. A pointer to a field of another value, such as another model's, compiles and fails at that point.

## What the compiler catches

A toggle can't take a product's name, which is a `string`. `form.NewToggle(&p.Name)` doesn't compile:

```text
cannot use &p.Name (value of type *string) as *bool value in argument to form.NewToggle
```

A constructor that accepts several types lists them. `form.NewTextarea(&p.Stock)` over the `int` stock gives:

```text
int does not satisfy form.Textual (int missing in ~string | *string)
```

[Resource hooks](../../resources/lifecycle-hooks.md) are methods with typed signatures, so a typo such as `products.BeforeSafe(...)` can't turn into a function that never runs:

```text
products.BeforeSafe undefined (type *halogen.Resource[models.Product, models.User] has no field or method BeforeSafe)
```

A hook that leaves out the context, or takes another model's record, fails against `BeforeSave`'s `func(ctx context.Context, record *M) error` in the same way. A resource's `Policy` holds its abilities as functions over its own model, so an ability written for categories doesn't compile as a product's:

```text
cannot use func(*models.Category) auth.Ability[models.User] {…} (value of type func(*models.Category) "go.laravel.com/auth".Ability[models.User]) as func(record *models.Product) "go.laravel.com/auth".Ability[models.User] value in struct literal
```

[Compiler diagnostics](../reference/compile-errors.md) lists the common ones with their fixes.

## What the boot check catches

Two valid resources can still choose the same slug. A `TextInput` takes text and numbers alike, and its setters' types don't depend on its field's, so `MinValue` compiles on a text field too. Each builder records the problems it finds. The panel's `Register` returns every problem of the panel and its resources, joined with `errors.Join`, and the application refuses to start and names each one. For Shop with a second products resource and a stock bound on the name, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has two resources with the slug products: give one another with Slug
halogen: the admin panel's products resource: its form: the form's component 1: the name field is text, which MinValue, MaxValue and Step can't bound: use MinLength and MaxLength
```

The boot check also covers:

- the panel's ID and each resource's slug in kebab case, and a renderer and an access ability on the panel;
- a table on each resource, fields that are columns of the resource's model, two fields on one column, and a form field named `version` beside the version check;
- in a panel with tenants, a user type that implements `tenancy.HasTenants[T]`, a tenant model that implements `tenancy.Tenant`, and what each resource declares of its tenant: the column of the tenant's key, of the key's type, a parent that a resource of the panel owns, or a join table to the tenants, with no field, column or filter that lets a user choose it;
- the tenancy's own setters: each needs `Tenant`, a tenant domain is a host with one `{tenant}` label and takes no route prefix or slug attribute, and a required subscription needs a billing provider of the panel's tenants.

A pointer to a field of another value reports:

```text
a field of type string isn't a column of Product: pass a pointer to one of its columns' fields, such as &p.Name
```

The [boot report](../reference/boot-errors.md) groups the rest by area. Shop's tests build the application as `laraveltest.New` does, which fails the test with the joined report, so every test runs these checks. This test does nothing else:

::include[../../../go/examples/shop/docs/concepts/type-safety/tests/panel_test.go#concepts/type-safety/8]{meta='title="tests/panel_test.go"'}

A declaration that boots doesn't prove that a production migration ran. Run your application's migrations, then [`halogen:doctor`](../../test-and-deploy/doctor.md) to check the connected database and the deployment's settings.

## What a request checks

| Input or condition | Failure behavior |
|---|---|
| Record key and resource scope | `404` for unreachable records, and a danger toast with no write on a save |
| User's policy ability | The denial's status and message, and a danger toast with no write on a save |
| Field value and validation rules | Field errors and no write |
| Submitted record version | The conflict flash instead of overwriting a newer version |
| List query | Only the table's sortable and searchable columns, its filters, its tabs and its page sizes take part |

A list's page size is one of the sizes that its table's `Paginated` names, 10, 25, 50 and 100 unless it names others. Any other `per_page` reads the table's default size, its first one or the one that `DefaultPaginationPageOption` names. A filter that the table doesn't declare stays out of the query, and a `tab` that names none of its tabs opens its default tab. These checks keep the query to the table's own choices, and don't prove that a query is cheap.

A valid panel can still receive a stale version or meet revoked access. [Validate input](../../forms/validation.md) covers the rules of each field, and your tests need those cases as well as a boot check.

## Why it works this way

Go's generics put a field's type where a builder uses it: the constructor's type parameter is the field's type, so a field of the wrong kind fails to compile. Go's types don't carry a field's column or its name in the database, and a setter can't require more of the field than its constructor did. The panel therefore reads the columns from the model's fields when it registers, through the framework's own reading of the model, and checks there what each setter needs. Filament's string declarations leave both kinds of error until a request.

The boot sees the registered panel as a whole, such as which resource owns the parent records that another resource's ownership goes through. Request checks then use the user, the database and the submitted values, which neither the compiler nor the boot can predict. In Rust, the compiler catches some of the problems that Go's boot reports, such as a numeric bound on a text column, and Go reports them before the application serves a request.

The cost is a check that runs when the application starts rather than in your editor, and a test that builds the application brings it back into `go test`. A boot that succeeds rules out an invalid declaration, but it doesn't show that a policy allows the right people. [Test policy outcomes](../../test-and-deploy/test-resources.md#authorization) separately.

## See also

- Reference: [Diagnose a failed boot](../reference/boot-errors.md)
- How-to: [Validate input](../../forms/validation.md)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
- Testing: [Test authorization](../../test-and-deploy/test-resources.md#authorization)
