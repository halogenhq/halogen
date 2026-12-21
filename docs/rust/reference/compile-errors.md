---
title: Compiler diagnostics
description: Find exact diagnostics, their causes and configuration fixes for this declaration area.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Match the first compiler message to the type, method or attribute it names. Your application supplies the model names and source paths. If compilation succeeds and startup fails, read the [boot report](boot-errors.md).

## Common compile errors

### A resource over a struct that isn't a model

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

The resource macro needs a Laravel Rust model. Apply `#[model]` to `Draft` if it represents a stored record, or change the resource's `model` argument to the model you meant to manage.

### A component that doesn't fit the column

The `form` function takes and returns a `Form<Product>`. The column belongs to the correct model, but the [toggle](../../forms/toggle.md) requires a boolean value.

::include[../../../rust/examples/shop/tests/compile_fail/reference/compile_errors/component_doesnt_fit_column.rs#reference/compile-errors/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a boolean component can't show a column of type `String`
```

<details>
<summary>Columns accepted by boolean controls</summary>

```text
`Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

Use `Toggle::new(Product::featured)` to edit the flag. To edit the name, import `TextInput` from `halogen::form` and use `TextInput::new(Product::name)`.

### A policy without a method

```text
error[E0277]: `ProductPolicy` lacks a method that `#[halogen::resource]` authorizes with
```

<details>
<summary>Required policy signatures</summary>

```text
a resource's policy has `pub fn view_any(user: &User)`, `pub fn create(user: &User)`, `pub fn update(user: &User, record: &Post)` and `pub fn delete(user: &User, record: &Post)`, and for its View page `pub fn view(user: &User, record: &Post)`, which `update` stands for when it lacks one
a resource with `soft_deletes` also has `pub fn restore(user: &User, record: &Post)` and `pub fn force_delete(user: &User, record: &Post)`
each returns `bool`, `Access`, or a `laravel::Result` of either, and may be `async`
```

</details>

Check `ProductPolicy` for public `view_any`, `create`, `update` and `delete` methods. Use `&Product` for the record argument here. Add `view` for independent View access and both `restore` and `force_delete` for soft deletes. See [policy methods](../../users-and-access/policies.md).

### An action of another resource

```text
error[E0277]: `MarkAsShipped` isn't an action of `ProductResource`
```

<details>
<summary>Record action registration</summary>

```text
implement `halogen::Action<{R}>` for `{Self}`, and add it to the resource's `record_actions`
```

</details>

Register `MarkAsShipped` on `OrderResource`. For a product operation, [write an action](../../actions/index.md#write-an-action) implementing `halogen::Action<ProductResource>` and add it to that resource's record actions.

### A column of another model

```text
error[E0277]: `laravel::model::Column<Order, String>` isn't a column of `Product`
```

<details>
<summary>Columns for related values</summary>

```text
a relationship's column is a column of its related model, as in `TextColumn::relationship(Post::user, User::name)`
```

</details>

Use `Product::name` for the product's own name. To display its category, give `TextColumn::relationship` the relation on the product and the label column on the category, `Product::category` and `Category::name`.

## Slug spelling

```text
a resource's slug is one path segment in kebab case, lowercase ASCII letters and digits joined by dashes, such as `blog-posts`
```

Set `slug = "blog-posts"` on the resource. Use a single dash between words and keep the whole slug in one path segment. For a slug supplied at runtime, see the [boot diagnostic](boot-resources.md#slug-spelling).

## See also

- **Reference** [Diagnose a failed boot](boot-errors.md)
- **Testing** [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- **How-to** [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
