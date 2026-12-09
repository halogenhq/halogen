---
title: Halogen and its alternatives
description: Compare Halogen with Filament and Rust admin panels, including their trade-offs and the sources behind each comparison.
type: concept
related:
  - getting-started/coming-from-filament
  - reference/filament-map
  - core-concepts/type-safety
  - core-concepts/performance
prerequisites:
  - getting-started/index
filament: Panel
---

Halogen connects Rust model columns, policies and actions to a panel drawn from a versioned schema. Choosing between it and another admin panel means weighing the application’s language, rendering model, extension work and deployment needs. The comparisons below use pinned source commits and published crate versions so you can inspect the behavior behind each claim.

## Filament 6

Filament 6 requires PHP 8.3, Livewire 4.4.9 or later and Laravel 12 or later ([dependencies][f6-composer], [upgrade guide][f6-upgrade]). Halogen shares its vocabulary for resources, fields, tables and actions, while expressing declarations through Rust types. The [Filament map](../reference/filament-map.md) lists corresponding names.

| Concern | Filament 6 | Halogen |
|---|---|---|
| Rendering | Livewire, Alpine.js and Tailwind CSS; `spa()` uses Livewire navigation ([overview][f6-intro], [panel configuration][f6-panel]) | Inertia resource, account and custom pages, drawn by the panel’s selected [renderer](../extending/renderers.md) |
| Field binding | String names such as `TextInput::make('name')` ([resources][f6-resources]) | Typed columns such as `TextInput::new(Product::name)`; incompatible field and column types fail compilation |
| Browser conditions | `visibleJs` and `hiddenJs` evaluate JavaScript ([source][f6-hidden]) | [Typed conditions](../forms/conditions.md), evaluated by the browser and checked on the server |
| Script policy | Script nonces are supported; Alpine and Livewire require `'unsafe-eval'`, and strict `style-src` is unsupported ([security][f6-security]) | Nonce-based scripts without `'unsafe-eval'`; stylesheet elements use nonces, while style attributes allow `'unsafe-inline'` ([CSP](../production/csp.md)) |
| Resource policies | Missing methods allow access unless strict authorization is enabled ([authorization][f6-resources]) | Required policy methods are compile-time contracts ([Authorization](../core-concepts/authorization.md)) |
| Bulk deletion | Uses `deleteAny()` unless individual authorization is enabled ([authorization][f6-resources]) | Checks `delete` per selected record and skips denied records |
| Selection cap | 10,000 records ([upgrade guide][f6-upgrade]) | 1,000 records by default ([Security](../production/security.md)) |
| Custom fields | Blade or JavaScript components ([custom fields][f6-custom]) | Renderer components or custom elements with Rust-exported TypeScript props ([Custom components](../extending/custom-components.md)) |
| Deployment | `filament:upgrade` maintains assets; `filament:optimize` maintains caches ([deployment][f6-deploy]) | Embedded renderer bundle; application themes and asset modules have their own builds |
| Tests | Livewire component tests ([testing][f6-testing]) | Typed HTTP requests through the panel’s routes ([Testing](../testing/index.md)) |

Both projects protect file paths and spreadsheet exports and limit processing. Their security guides describe the defaults and opt-outs; assess those against the operations your application exposes.

## Where Filament leads

Filament provides a [community plugin directory][f-plugins] and first-party integrations for Spatie’s media library, settings and tags ([packages][f6-packages]). Its panels package contains 65 [locale directories][f6-lang]. Halogen supplies English messages, with application catalogs for other [languages](../panels/languages.md).

A Filament field can use a Blade view and Alpine.js. A Halogen component requires TypeScript and an [asset module](../extending/asset-modules.md). Rust resource changes require compilation, which adds development time in exchange for checking column types and policy contracts before requests run.

Halogen supplies one renderer, React. The [renderer contract](../extending/renderer-contract.md) defines how to implement another, but assess the available components and plugins separately from that contract. A plugin that already solves your application’s problem can outweigh architectural preferences.

## Filament’s Inertia pages

The `feat/inertia-pages` branch defines an `InertiaPlugin` for React, Vue or Svelte custom pages. Livewire owns the shell and navigation. Resource pages are excluded because their record lifecycle depends on Livewire ([page documentation][fip-pages], [implementation][fip-interacts]).

That design requires the application’s Inertia adapter, Vite integration and Node dependencies. Its external-navigation integration allows prop reloads without changing browser history. [Filament pull request #20504][fip-pr] and [Inertia pull request #3259][inertia-pr] are closed and unmerged. The [related discussion][fip-discussion] distinguishes JavaScript components from the Inertia page proposal.

Halogen’s whole panel is an Inertia application, including resource and authentication pages. The renderer includes the adapter and its compiled bundle, so serving a panel without custom frontend code requires no Node toolchain.

## Filament for Rust

Filament’s `5.x` monorepo contains a Rust implementation under `rust/filament`. The compared commit requires Laravel for Rust 0.2 and labels the implementation experimental ([manifest][fr-cargo], [README][fr-readme]). Its [overview][fr-overview] describes React and Inertia panels, pages, schemas and forms with string field names. The [crates.io entry][fr-crate] is a `0.1.0-alpha.1` placeholder.

The [cross-language specification][f-spec] defines shared concepts. It does not establish every implementation’s feature coverage; consult the Rust implementation’s own source when evaluating it.

## Admin crates for Laravel for Rust

| Crate | Compared version | Framework requirement | Rendering and field binding |
|---|---|---|---|
| [laravel-rust-admin][lra-crate] | 0.1.1 | 0.1 | Embedded frontend; string field names and application input structs ([README][lra-readme]) |
| [navis][navis-crate] | 0.2.0 | 0.3 | Server-rendered pages with htmx; typed model columns ([README][navis-readme]) |
| [laravel-admin][la-crate] | 0.1.0 | 0.2 | Application’s Inertia and React frontend; string field names ([README][la-readme]) |
| [larakit][larakit-crate] | 0.5.3 | 0.3 | Application’s Inertia and `@larakit/react` frontend; string keys, typed value closures and sort columns ([README][larakit-readme]) |
| Halogen | Repository workspace | 0.3 | Inertia with an embedded renderer; typed model columns |

The dependency requirements come from the published manifests: [laravel-rust-admin](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/Cargo.toml), [navis](https://docs.rs/crate/navis/0.2.0/source/Cargo.toml), [laravel-admin](https://docs.rs/crate/laravel-admin/0.1.0/source/Cargo.toml) and [larakit](https://docs.rs/crate/larakit/0.5.3/source/Cargo.toml). Larakit’s manifest requires 0.3 despite its README’s closing 0.2 requirement.

Navis combines typed columns with server rendering. Laravel-rust-admin writes through application input structs, allows operations through its default authorization hooks and uses undocumented framework query helpers ([resource source][lra-resource], [model source][lra-model]). Its README identifies SQLite as its tested engine and describes relationship-picker and upload limits. Halogen requires resource policy methods and tests PostgreSQL, MySQL, MariaDB and SQLite.

## Why it works this way

Halogen uses Rust types to connect fields, columns, policies and actions, then sends a schema to the renderer. This separates server behavior from drawing the panel and shares prop definitions between Rust and TypeScript. The costs include compilation and a frontend build for custom components.

The [benchmark](../core-concepts/performance.md) measures Halogen’s reference application against its own baseline. It does not rank these projects. Measure the queries, payloads and interactions your application needs before drawing a performance conclusion.

Filament links pin the source commits for the compared APIs. Published crate links pin their README and manifest versions. These sources make the scope of the comparison inspectable without treating a project name as a promise of coverage.

## See also

- Concept: [Halogen for Filament developers](../getting-started/coming-from-filament.md)
- Reference: [Filament to Halogen](../reference/filament-map.md)
- Concept: [Performance](../core-concepts/performance.md)
- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)

[lra-crate]: https://crates.io/crates/laravel-rust-admin
[lra-readme]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/README.md
[lra-model]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/src/model.rs
[lra-resource]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/src/resource.rs
[navis-crate]: https://crates.io/crates/navis
[navis-readme]: https://docs.rs/crate/navis/0.2.0/source/README.md
[la-crate]: https://crates.io/crates/laravel-admin
[la-readme]: https://docs.rs/crate/laravel-admin/0.1.0/source/README.md
[larakit-crate]: https://crates.io/crates/larakit
[larakit-readme]: https://docs.rs/crate/larakit/0.5.3/source/README.md
[f6-composer]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/composer.json
[f6-intro]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/01-introduction/01-overview.md
[f6-resources]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/03-resources/01-overview.md
[f6-panel]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/05-panel-configuration.md
[f6-security]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/09-advanced/06-security.md
[f6-testing]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/10-testing/01-overview.md
[f6-deploy]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/13-deployment.md
[f6-upgrade]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/14-upgrade-guide.md
[f6-custom]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/packages/forms/docs/22-custom-fields.md
[f6-hidden]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/packages/schemas/src/Components/Concerns/CanBeHidden.php
[f6-packages]: https://github.com/filamentphp/filament/tree/78beda3667584168a3b597baacfacc62893950bb/packages
[f6-lang]: https://github.com/filamentphp/filament/tree/78beda3667584168a3b597baacfacc62893950bb/packages/panels/resources/lang
[f-plugins]: https://filamentphp.com/plugins
[f-spec]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/specification/README.md
[fr-cargo]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/rust/filament/Cargo.toml
[fr-readme]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/rust/filament/README.md
[fr-overview]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/rust/docs/01-introduction/01-overview.md
[fr-crate]: https://crates.io/crates/filament-rust
[fip-pages]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/docs/06-navigation/02-custom-pages.md
[fip-interacts]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/packages/panels/src/Pages/Concerns/InteractsWithInertia.php
[fip-pr]: https://github.com/filamentphp/filament/pull/20504
[fip-discussion]: https://github.com/filamentphp/filament/discussions/20644
[inertia-pr]: https://github.com/inertiajs/inertia/pull/3259
