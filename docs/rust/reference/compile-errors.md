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

Find the message reported by your declaration, then correct the named configuration. Examples use Shop names; your report substitutes application types, columns and paths. [Types and boot checks](../concepts/type-safety.md) explains when these checks run.

## Common compile errors

### A resource over a struct that isn't a model

```text
error[E0277]: the trait bound `Draft: Model` is not satisfied
```

Apply the framework’s `#[model]` to the managed struct or name the intended model in the resource.

### A component that doesn't fit the column

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((Toggle::new(Product::name),))
}
# fn main() {}
```

```text
error[E0277]: a boolean component can't show a column of type `String`
```

<details>
<summary>Compiler notes from the declaration</summary>

```text
`Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

Bind boolean components to a boolean column such as `Product::featured`, or use a text component for names.

### A policy without a method

```text
error[E0277]: `ProductPolicy` lacks a method that `#[halogen::resource]` authorizes with
```

<details>
<summary>Compiler notes from the declaration</summary>

```text
a resource's policy has `pub fn view_any(user: &User)`, `pub fn create(user: &User)`, `pub fn update(user: &User, record: &Post)` and `pub fn delete(user: &User, record: &Post)`, and with `view = true`, `pub fn view(user: &User, record: &Post)`
a resource with `soft_deletes` also has `pub fn restore(user: &User, record: &Post)` and `pub fn force_delete(user: &User, record: &Post)`
each returns `bool`, `Access`, or a `laravel::Result` of either, and may be `async`
```

</details>

Implement all policy abilities the resource requires. Include view for an independently authorized View page and restore/force-delete for soft deletion.

### An action of another resource

```text
error[E0277]: `MarkAsShipped` isn't an action of `ProductResource`
```

<details>
<summary>Compiler notes from the declaration</summary>

```text
implement `halogen::Action<{R}>` for `{Self}`, and add it to the resource's `record_actions`
```

</details>

Place the action on the resource it implements, or implement the matching resource action trait.

### A column of another model

```text
error[E0277]: `laravel::model::Column<Order, String>` isn't a column of `Product`
```

<details>
<summary>Compiler notes from the declaration</summary>

```text
a relationship's column is a column of its related model, as in `TextColumn::relationship(Post::user, User::name)`
```

</details>

Use a column of the resource model. For related values, select the relationship constructor and its related model’s column.

## Slug spelling

```text
a resource's slug is one path segment in kebab case, lowercase ASCII letters and digits joined by dashes, such as `blog-posts`
```

Declare `slug = "blog-posts"` on the resource rather than an underscore, slash or uppercase spelling. Runtime slugs have a separate [boot diagnostic](boot-resources.md#slug-spelling).

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
