---
title: Choosing Halogen
description: Compare how Go panels bind models, enforce access, translate interface messages and deliver custom controls.
type: explanation
related:
  - getting-started/coming-from-filament
  - getting-started/quickstart
  - concepts/type-safety
  - reference/databases
prerequisites:
  - getting-started
---

Choose one operation with different rules for two users. In Shop, staff can find a product, but only admins see its cost and change its price. Try that price change in each panel you're considering. Check the response to a direct request by a staff member as well as the form an admin sees.

## Application and rendering choices

Halogen runs inside your Laravel Go application. A [resource](quickstart.md) connects a model to its policy, form and table. The panel sends a schema and the values the user may read as Inertia props. The React renderer draws the controls.

| Area | What to check |
|---|---|
| Model | Bind your price type and load the product's categories through a relationship. |
| Access | Verify that staff never receive the cost and that a direct price edit fails. |
| Storage | Search for product names under your [database's search rules](../reference/databases.md#search). |
| Browser | Filter the list, visit a product and return to the same rows. |
| Language | Check field names, validation errors and the confirmation after saving. |
| Extensions | Add a page through a plugin and identify controls that need their own asset module. |
| Delivery | Deploy the application binary, public files and any workers the operation uses. |

The `react` package embeds the panel bundle. A change to the form needs a Go build. A theme or a custom control can also require a frontend build.

## Filament's vocabulary and ecosystem

[Filament](https://filamentphp.com/) works with PHP and Livewire. If your application uses PHP, check the [plugin directory](https://filamentphp.com/plugins) for maintained integrations that fit your release.

[Halogen for Filament developers](coming-from-filament.md) maps familiar declarations to Go. A Filament plugin depends on the PHP application. Estimate how much of its work a Halogen plugin, [render hook](../../extending/render-hooks.md) or custom element can cover.

Halogen maintains English (`en`) and Vietnamese (`vi`) in core and every official plugin. Budget for [your own catalog](../../panels/languages.md) to add other languages and to translate application labels such as **In stock**.

## Other Go panels [#other-rust-panels]

Inspect [GoAdmin's adapters](https://github.com/GoAdminGroup/go-admin/tree/master/adapter) and the `presets` package and [module dependencies](https://github.com/qor5/admin/blob/main/go.mod) of [QOR5 Admin](https://github.com/qor5/admin). Check how each panel would use your application's sessions, models and policies.

Give each prototype the same records. Inspect the SQL for the category picker, submit a price that fails validation and ship an order. The order workflow shows the work beyond a generated form.

## Costs of typed declarations

The compiler catches a toggle bound to a string. A pointer to a field of the right type on the wrong model can compile. Halogen resolves field pointers when the panel registers, so include a test that boots your application.

Your team decides who may see cost and which orders can ship. Include [tests of allowed and denied requests](../../test-and-deploy/test-resources.md#forms) and inspect the queries on production-sized data.

## Why it works this way

A shared [schema](../../shared/schema.md) lets Go and Rust use the same renderer. You can change field declarations in Go and keep the browser controls. For a custom control, your team owns its browser behavior and the code that reads its props.

The Forge's [request benchmark](https://github.com/halogenhq/halogen/actions/workflows/bench.yml) measures its own lists and operations. Compare the same measures on your workflow, including latency, query counts and response sizes.

## See also

- [Requirements and compatibility](compatibility.md) (reference)
- [Types, boot checks and request checks](../concepts/type-safety.md) (explanation)
- [Install Halogen](installation.md) (how-to)
