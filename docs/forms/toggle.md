---
title: Toggle and Checkbox
description: Edit a boolean with a switch or ask for explicit agreement with a checkbox.
type: reference
related:
  - forms/checkbox-list
  - forms/field-basics
  - forms/validation
---

Both controls write a boolean. Use a switch for a setting and a checkbox for a statement the user can accept.

## Toggle

::include[../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/1]{meta='title="src/admin/resources/products.rs" preview="The product form shows the Aria Wireless Headphones with Featured switched on."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/1]{meta='title="admin/products.go"'}

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Icons | `on_icon`, `off_icon` | `OnIcon`, `OffIcon` | Distinguish the two states by icon. |
| Colors | `on_color`, `off_color` | `OnColor`, `OffColor` | Color each state independently. |
| Label position | `without_inline` | `WithoutInline` | Put the label above the switch. |
| Agreement | `accepted`, `declined` | `Accepted`, `Declined` | Require the switch to be on or off. |

<details>
<summary>Initial state, icons, colors and position</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/3]{meta='title="src/admin/resources/products.rs" preview="The Featured switch starts on when creating a product."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/5]{meta='preview="Featured is on with a star inside the switch."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/6]{meta='preview="The Featured switch is on in green."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/7]{meta='preview="A Featured label above a switch that is on."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/7]{meta='title="admin/products.go"'}

</details>

## Checkbox

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-1]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 for Ethan Carter has Gift wrap checked beside the order details."'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/orders.go#forms/toggle/checkbox-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Agreement | `accepted`, `declined` | `Accepted`, `Declined` | Require a checked or unchecked box. |

A required boolean can be false. Use :rust[`accepted`]:go[`Accepted`] when the user must agree.

<details>
<summary>Start checked or require agreement</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-3]{meta='title="src/admin/resources/orders.rs" preview="Gift wrap starts checked on the Create form."'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/orders.go#forms/toggle/checkbox-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-4]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/cancel_order.go#forms/toggle/checkbox-4]{meta='title="admin/cancel_order.go"'}

</details>
