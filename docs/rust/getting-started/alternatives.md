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

Choose a panel for the application you'll maintain. Halogen fits a Laravel for Rust application whose team wants typed record declarations and a prebuilt SPA renderer. Existing plugins, your team's language experience and your deployment constraints can matter more than any builder's syntax.

## Application and rendering choices

Halogen works with your application's Laravel for Rust models and policies. `TextInput::new(Product::name)` carries the column's value type and its model. A resource names its policy, and a policy that lacks a required ability fails compilation.

The renderer you choose draws a neutral schema that Inertia carries. `halogen-react` embeds its built browser assets in the application binary. A resource change needs a Rust build, and a custom renderer component needs frontend code and an asset build of its own.

| Decision | What to evaluate in Halogen |
|---|---|
| Existing application | Laravel for Rust services and model conventions |
| Data declarations | Typed columns, relationship builders and policy methods |
| Browser behaviour | Inertia pages and the chosen renderer's controls |
| Deployment | Embedded panel assets, with the application's storage and public assets |
| Extensions | Server plugins, themes, custom elements and renderer components |
| Verification | Boot checks, typed HTTP helpers and conformance cases |

A working resource doesn't show that every workflow of your application fits its defaults. Before you commit to a framework, prototype a difficult relationship, a role's denial and a custom operation.

## Filament's vocabulary and ecosystem

Filament's [documentation](https://filamentphp.com/docs) is the reference for familiar concepts such as Panel, Resource, Field, Column and Action. Halogen keeps those words and expresses its declarations through Rust types and Laravel for Rust services.

For a PHP application, Filament keeps the application's language and framework. Look in its [plugin directory](https://filamentphp.com/plugins) for an existing integration before you write your own, and check that plugin's supported versions, maintenance and fit.

Filament leads in the breadth of its PHP ecosystem and its ready-made integrations. Halogen's default catalog is English, and application catalogs provide other languages. A team used to Blade and Livewire also needs TypeScript to write custom renderer components.

Halogen ships one renderer, React. The renderer contract allows other implementations, but it doesn't stand in for one that exists. Check the components you need in the renderer you'll deploy.

## Other Rust panels

Check each crate's published manifest and source against your framework version. A similar name and an admin panel description don't prove compatible dependencies or matching workflows.

The published [`laravel-rust-admin` source](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/) is one point of comparison, and [`navis`](https://docs.rs/navis) and [`larakit`](https://docs.rs/larakit) are other implementations to inspect. Read their own documentation for model binding, authorization, rendering and extensions, rather than translating Halogen's examples into their APIs.

Build the same small task with each candidate: list products, validate a price, deny a staff member's write and run one order operation. Inspect the generated SQL and the response data as well as the visible result. Confirm that the candidate supports your database engine and your deployment.

## Costs of typed declarations

Typed columns catch an incompatible control before any request. Required policy methods expose a missing authorization declaration. Boot checks catch combinations that compile on their own but don't form a valid panel.

Those guarantees cost compilation time, and they can bring trait diagnostics. They don't choose your business policy or prove that your queries use suitable indexes, so you still need workflow tests and deployment checks.

The embedded renderer lets an ordinary panel declaration ship without a frontend build. A custom frontend component still needs an asset module, dependency versions and a CSP configuration. Count that work when you compare a panel with a custom application frontend.

## Why it works this way

Halogen separates record operations from their drawing in the browser through a contract that both backend editions share. It uses the framework's own models and policies, so a panel takes part in the application's existing services.

Filament supplies coverage and names, not a PHP API to translate method by method. Rust bounds, typed action identifiers and a neutral schema make different trade-offs. [Halogen for Filament developers](coming-from-filament.md) lists the concrete differences.

The [request benchmark](../concepts/performance.md) measures Halogen against its own baseline and doesn't rank these projects. Compare latency, transfer size and maintenance work on a representative workflow of your own.

## See also

- Reference: [Filament name map](../reference/filament-map.md)
- Explanation: [Types and checks](../concepts/type-safety.md)
- How-to: [Build a plugin](../plugins/build.md)
- Tutorial: [Build your first resource](quickstart.md)
