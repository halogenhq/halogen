---
title: Choosing Halogen
description: Compare the application stack, type checks, rendering and extension work before choosing an admin panel.
type: explanation
related:
  - getting-started/coming-from-filament
  - reference/filament-map
  - concepts/type-safety
  - concepts/performance
prerequisites:
  - getting-started
---

Choose a panel around the application you need to maintain. Halogen fits Laravel for Rust applications whose team wants typed record declarations and a prebuilt SPA renderer. Existing plugins, language experience and deployment constraints can matter more than a particular builder syntax.

## Application and rendering choices

Halogen uses your application's Laravel for Rust models and policies. `TextInput::new(Product::name)` carries both the column's value type and its model. A resource names its policy, and missing required abilities fail compilation.

The selected renderer draws a neutral schema carried by Inertia. `halogen-react` embeds its built browser assets in the application binary. A resource change needs a Rust build; a custom renderer component needs frontend code and its own asset build.

| Decision | What to evaluate in Halogen |
|---|---|
| Existing application | Laravel for Rust services and model conventions |
| Data declarations | Typed columns, relationship builders and policy methods |
| Browser behaviour | Inertia pages and the selected renderer's controls |
| Deployment | Embedded panel assets plus application storage and public assets |
| Extensions | Server plugins, themes, custom elements and renderer components |
| Verification | Boot checks, typed HTTP helpers and conformance cases |

A working resource doesn't establish that all your application's workflows fit its defaults. Prototype a difficult relationship, a role denial and a custom operation before committing to a framework.

## Filament's vocabulary and ecosystem

Filament's [documentation](https://filamentphp.com/docs/6.x/introduction/overview) is the reference for familiar concepts such as Panel, Resource, Field, Column and Action. Halogen retains those words while expressing declarations through Rust types and Laravel for Rust services.

For a PHP application, Filament avoids changing the application's language and framework. Its [plugin directory](https://filamentphp.com/plugins) is also a place to check for an existing integration before writing your own. Evaluate the exact plugin's supported versions, maintenance and fit.

Filament leads in the breadth of its PHP ecosystem and ready-made integrations. Halogen's default catalog is English; application catalogs provide other languages. A team accustomed to Blade and Livewire also needs TypeScript skills for custom Halogen renderer components.

Halogen's shipped renderer is React. A renderer contract makes other implementations possible, but doesn't substitute for an available implementation. Check the components you need in the renderer you will deploy.

## Other Rust panels

Evaluate each crate's published manifest and source against your framework version. Similar names and an admin-panel description don't establish compatible dependencies or matching workflows.

The published [`laravel-rust-admin` source](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/) is one comparison point. [`navis`](https://docs.rs/navis) and [`larakit`](https://docs.rs/larakit) provide other implementations to inspect. Check their own documentation for model binding, authorization, rendering and extension procedures rather than translating Halogen examples into their APIs.

For each candidate, build the same small task: list products, validate a price, deny a staff write and perform one order operation. Inspect the generated SQL and response data as well as the visible result. Confirm your database engine and intended deployment with the candidate's supported configuration.

## Costs of typed declarations

Typed columns catch incompatible controls before a request. Required policy methods expose missing authorization declarations. Boot checks catch combinations that compile independently but don't form a valid panel.

Those guarantees cost compilation time and can introduce trait diagnostics. They don't choose a business policy or prove that queries use suitable indexes. You still need workflow tests and deployment checks.

An embedded renderer reduces application build requirements for ordinary panel declarations. Custom frontend components still require an asset module, dependency versions and CSP configuration. Include that work when comparing a panel with a custom application frontend.

## Why it works this way

Halogen separates record operations from their browser drawing through a contract shared across backend editions. It uses framework-native models and policies so a panel participates in the application's existing services.

Filament supplies coverage and names rather than a PHP API to translate method by method. Rust bounds, typed action identifiers and a neutral schema make different trade-offs. Read [Halogen for Filament developers](coming-from-filament.md) for the concrete differences.

The [request benchmark](../concepts/performance.md) measures Halogen against its own baseline. It doesn't rank these projects. Use your own representative workflow to compare latency, transfer size and maintenance work.

## See also

- Reference: [Filament name map](../reference/filament-map.md)
- Explanation: [Types and checks](../concepts/type-safety.md)
- How-to: [Build a plugin](../plugins/build.md)
- Tutorial: [Build your first resource](quickstart.md)
