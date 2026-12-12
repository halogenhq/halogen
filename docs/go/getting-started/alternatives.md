---
title: Choosing Halogen
description: Compare the work of connecting a panel to your Go models, enforcing access, extending the browser controls and deploying the application.
type: explanation
related:
  - getting-started/coming-from-filament
  - getting-started/quickstart
  - concepts/type-safety
  - reference/databases
prerequisites:
  - getting-started
---

Try the part of your store that has the most exceptions. For Shop, both admins and staff can find products, only admins see cost, and only admins can change prices. A useful comparison follows a price change all the way to the database, including a request by someone who can't make it.

## Application and rendering choices

Halogen runs inside a Laravel for Go application. A [resource](quickstart.md) ties a model to its policy, form and table. The panel sends the resulting schema and the values the user may read as Inertia props. The React renderer draws the controls.

| Decision | What to check in a prototype |
|---|---|
| Model binding | Can the form bind your price type and offer categories through the product's relationship? |
| Authorization | Does the staff member's response omit cost? Does a direct edit request fail? |
| Storage | Do product names match as expected under your [database's search rules](../reference/databases.md#search)? |
| Browser | Can a team member filter the list, visit a product and return to the same set of rows? |
| Extensions | Can a plugin register the extra page you need? Does a custom control need its own asset module? |
| Delivery | Can you deploy the application binary, your public files and any workers the workflow uses? |

The `react` package embeds the panel bundle. A change to the product form calls for a Go build. A theme or a component of your own can also require a frontend build. Check the work to deploy both before choosing where to customize the panel.

## Filament's vocabulary and ecosystem

If your application uses PHP, [Filament](https://filamentphp.com/) lets you keep your models and build the panel with PHP and Livewire. Look through its [plugin directory](https://filamentphp.com/plugins) for integrations you would otherwise maintain. Check each plugin's supported versions and who publishes it.

[Halogen for Filament developers](coming-from-filament.md) shows how a familiar field declaration translates to Go. A Filament plugin depends on the PHP application. For a Go project, check which parts you can cover with a Halogen plugin, a [render hook](../extending/render-hooks.md) or a custom element. Include translation work in that estimate. Halogen ships English messages and accepts translations and application catalogs.

## Other Go panels [#other-rust-panels]

Start with the integration points each project provides. [GoAdmin](https://github.com/GoAdminGroup/go-admin/tree/master/adapter) organizes its web framework integrations as adapters. For [QOR5 Admin](https://github.com/qor5/admin), inspect the `presets` package and the database dependencies in its [module manifest](https://github.com/qor5/admin/blob/main/go.mod). Check how each would use your application's sessions, model types and access rules.

Give each prototype the same product data, including a price that fails validation. Check the SQL for the category lookup and the response for a staff member. Then add an operation such as shipping an order. That shows how much code you need beyond the generated forms.

## Costs of typed declarations

Go catches a toggle bound to a string when you compile. A pointer to the right type on the wrong model can still compile. Halogen checks that pointer when the panel registers. A test that boots the application catches both kinds of mistakes before deployment.

Your team still has to decide who may see cost and which orders can ship. Budget for [tests of allowed and denied requests](../testing/forms.md) and for checking the queries against production-sized data.

## Why it works this way

The [schema](../../shared/schema.md) lets the same renderer draw forms for both Halogen editions. You can change most fields in Go while keeping the browser controls that ship with the renderer. When you need a control the renderer doesn't draw, your team takes on its browser behavior and its integration with the schema.

The Forge's [request benchmark](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/bench/bench_test.go) measures latency, query counts and response sizes for its own lists and operations. Use the same measures on your store's workflow before drawing conclusions about performance.

## See also

- Reference: [Requirements and compatibility](compatibility.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Install Halogen](installation.md)
