---
title: Choosing Halogen
description: Compare how Rust panels bind models, enforce policies, translate messages and deliver the browser interface.
type: explanation
related:
  - getting-started/coming-from-filament
  - reference/filament-map
  - concepts/type-safety
  - test-and-deploy/performance
prerequisites:
  - getting-started
---

Try a price change in each panel you're considering. In Shop, staff can find a product, but only admins can see its cost or change its price. Follow the edit from the form to the database and check what a staff member receives if they try the same request.

## Application and rendering choices

Halogen uses your Laravel Rust models and policies. In a [resource](quickstart.md), `TextInput::new(Product::name)` carries the model and the column's value type. The resource names its policy. A missing required ability fails compilation.

The panel sends the schema and authorized values to the browser through Inertia. The renderer draws the page. Use the same records and roles for each prototype so you can compare the results.

| Area | What to check |
|---|---|
| Model | Bind a price and choose a category through the product's relationship. |
| Policy | Inspect the staff member's response for cost and try a direct edit request. |
| Browser | Filter products, open one and return to the filtered rows. |
| Language | Switch languages and check the labels, validation errors and save confirmation. |
| Extensions | Add a custom operation and check whether it needs a plugin, theme or component. |
| Deployment | Build the binary and account for storage, public files and workers. |

## Filament's vocabulary and ecosystem

[Filament](https://filamentphp.com/docs) lets a PHP team keep its framework, Blade templates and Livewire components. Check its [plugin directory](https://filamentphp.com/plugins) for integrations you use. Review who maintains them and which versions they support.

[Halogen for Filament developers](coming-from-filament.md) maps familiar resources, fields, columns and actions to Rust. Budget for the application logic behind a PHP plugin and for TypeScript if you need custom controls.

Core and every official Halogen plugin support English (`en`) and Vietnamese (`vi`). For another language, include the cost of [maintaining your own catalog](../../panels/languages.md). Your application supplies its own product and order labels in each language.

## Other Rust panels

Check each project's published dependencies against your Laravel version. The [`laravel-rust-admin` source](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/), [`navis`](https://docs.rs/navis) and [`larakit`](https://docs.rs/larakit) offer starting points for comparison.

Use each project's own model binding, authorization and extension APIs. Validate a price, reject a staff edit and run one order operation. Inspect the SQL and confirm that the panel supports your database and deployment model.

## Costs of typed declarations

Typed columns catch incompatible controls at compile time. Boot checks catch settings that conflict when the panel registers. Account for compile times and the time it takes to interpret trait errors. Your [workflow tests](../../test-and-deploy/test-resources.md#forms) still need to cover policy decisions and queries against representative data.

Halogen ships the React renderer in `halogen-react`. Its embedded browser assets let you deploy a resource change with a Rust build. A custom renderer component also needs an asset module, a frontend build and a Content Security Policy that permits its assets.

## Why it works this way

Rust and Go share a [schema](../../shared/schema.md). That lets one renderer draw the page while the host's models and policies govern each operation. Check the controls in the renderer you intend to deploy.

The Forge's [request benchmark](../../test-and-deploy/performance.md#where-the-time-goes) measures its own workflows. Compare latency, transfer size and maintenance work on your prototype.

## See also

- [Filament name map](../reference/filament-map.md) (reference)
- [Types and checks](../concepts/type-safety.md) (explanation)
- [Build a plugin](../../extending/build-a-plugin.md) (how-to)
- [Build your first resource](quickstart.md) (tutorial)
