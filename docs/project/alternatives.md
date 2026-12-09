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

Halogen describes resources in Rust with typed builders and draws them in a single-page app. Choosing a panel also means choosing its language, extension model and deployment process. This comparison covers Filament on PHP, its Inertia experiment, Filament for Rust and independent Rust admin crates. The sources identify the versions compared.

## Filament 6

Filament 6's `6.x` branch requires PHP 8.3, Livewire 4.4.9 or later, and Laravel 12 or later ([dependencies][f6-composer], [upgrade guide][f6-upgrade]). Halogen uses Filament's names for shared concepts, with Rust constructors and typed arguments. The [Filament map](../reference/filament-map.md) translates those concepts.

| Concern | Filament 6 | Halogen |
|---|---|---|
| Rendering | Livewire, Alpine.js and Tailwind CSS. `spa()` uses Livewire navigation ([overview][f6-intro], [panel configuration][f6-panel]). | One Inertia app for resource, account and custom pages. The panel selects its [renderer](../extending/renderers.md) by type. |
| Fields | String column names, such as `TextInput::make('name')` ([resources][f6-resources]). | Typed columns, such as `TextInput::new(Product::name)`. A missing column or incompatible field type fails to compile. |
| Conditions | `visibleJs` and `hiddenJs` evaluate JavaScript ([source][f6-hidden]). | [Typed conditions](../forms/conditions.md) evaluated in the browser and checked by the server. |
| Script policy | Alpine and Livewire require `'unsafe-eval'`. Filament supports script nonces but does not support strict `style-src` ([security][f6-security]). | A nonce-based script policy without `'unsafe-eval'`. Stylesheet elements use nonces; style attributes retain `'unsafe-inline'` ([CSP](../production/csp.md)). |
| Missing policy method | Allows the operation unless strict authorization is enabled ([authorization][f6-resources]). | Required resource policy methods must exist for the code to compile ([Authorization](../core-concepts/authorization.md)). |
| Bulk deletion | Checks `deleteAny()` unless individual authorization is enabled ([authorization][f6-resources]). | Checks `delete` for each selected record and skips denied records. |
| Selection limit | 10,000 records ([upgrade guide][f6-upgrade]). | 1,000 records by default ([Security](../production/security.md)). |
| Custom fields | Blade views or JavaScript components; PHP signatures do not automatically produce TypeScript types ([custom fields][f6-custom]). | Renderer components or standard custom elements, with props exported from Rust ([Custom components](../extending/custom-components.md)). |
| Deployment | Asset maintenance through `filament:upgrade` and caches through `filament:optimize` ([deployment][f6-deploy]). | The renderer bundle is embedded in a crate. Your own themes and asset modules need their own build. |
| Tests | Livewire component tests ([testing][f6-testing]). | Typed HTTP requests through the panel's routes ([Testing](../testing/index.md)). |

Both projects protect file paths and spreadsheet exports and cap processing. Filament's upgrade guide documents its defaults and opt-outs; Halogen's [security guide](../production/security.md) records its protections and limits. Compare those details against your application's requirements.

## Where Filament leads

Filament has an established PHP ecosystem, a [community plugin directory][f-plugins] and first-party packages for Spatie's media library, settings and tags ([packages][f6-packages]). Its panels package includes 65 locale directories ([translations][f6-lang]). Halogen ships English messages; an application supplies its other catalogs ([Languages](../panels/languages.md)).

A custom Filament field can be a Blade view with Alpine.js. A custom Halogen component requires TypeScript and an [asset module](../extending/asset-modules.md) build. Changes to Rust resources also require compilation. That takes time during development, while checking column types and policy contracts before a request runs.

Halogen uses React as its renderer. The [renderer contract](../extending/renderer-contract.md) permits other implementations, but choosing Halogen also means checking whether its renderer and available plugins suit your application. A contract alone does not provide an ecosystem.

## Filament's Inertia pages

Filament's `feat/inertia-pages` experiment added an `InertiaPlugin` for React, Vue or Svelte custom pages. Livewire retained the shell and navigation. Resource pages were excluded because they depend on Livewire's record lifecycle ([custom pages][fip-pages], [source][fip-interacts]).

The application supplied Inertia, its adapter, Vite integration and Node dependencies. The experiment depended on Inertia's unreleased external-navigation APIs. Partial reloads changed props without changing the address bar or history ([custom pages][fip-pages]).

[Filament pull request #20504][fip-pr] and [Inertia pull request #3259][inertia-pr] closed unmerged on 2026-12-02. The linked [discussion][fip-discussion] separates JavaScript components from that experiment. Treat the branch as evidence of a design, rather than an API a released Filament panel provides.

Halogen makes the whole panel an Inertia app, including resource pages and authentication. Its renderer includes the Inertia adapter. An application without custom frontend code needs no Node toolchain to serve the panel.

## Filament for Rust

Filament's monorepo contains a Rust implementation under `rust/filament`. At the compared commit it depends on Laravel for Rust 0.2 and describes itself as experimental ([manifest][fr-cargo], [README][fr-readme]). Its [overview][fr-overview] covers panels, pages, schemas and forms rendered through React and Inertia, with string field names. The crates.io entry is a `0.1.0-alpha.1` placeholder ([registry][fr-crate]).

Filament also maintains a [cross-language specification][f-spec]. It defines shared concepts, without promising that each implementation supplies every feature. Read the Rust implementation's own documentation when assessing its coverage. Halogen follows that conceptual coverage through its own typed resource, table, action and policy APIs.

## Admin crates for Laravel for Rust

The published manifests and READMEs show different choices for frontend integration and field binding:

| Crate | Compared version | Laravel for Rust | Frontend | Field binding |
|---|---|---|---|---|
| [laravel-rust-admin][lra-crate] | 0.1.1 | 0.1 | Prebuilt frontend embedded in the crate | String names and application input structs ([README][lra-readme]) |
| [navis][navis-crate] | 0.2.0 | 0.3 | Server-rendered pages with htmx; no frontend build | Typed model columns ([README][navis-readme]) |
| [laravel-admin][la-crate] | 0.1.0 | 0.2 | Inertia and the application's React frontend | String field names ([README][la-readme]) |
| [larakit][larakit-crate] | 0.5.3 | 0.3 | Inertia and the application's `@larakit/react` package | String keys, typed value closures and typed sort columns ([README][larakit-readme]) |
| Halogen | Repository workspace | 0.3 | Inertia; prebuilt renderer embedded in its crate | Typed model columns |

Navis offers typed columns with a server-rendered architecture, so that property alone does not distinguish Halogen. Larakit's manifest requires Laravel for Rust 0.3, although its README's closing requirements paragraph says 0.2. The table uses the published manifest.

Laravel-rust-admin illustrates another trade-off. Its resource writes through the application's validated input structs. Its default authorization hooks allow operations unless overridden, and its source uses undocumented framework query helpers ([resource source][lra-resource], [model source][lra-model]). Halogen requires resource policy methods and generates database access in your application's crate through documented framework APIs.

Laravel-rust-admin's README says its tested engine is SQLite and lists limits around relationship pickers and file uploads. Halogen tests PostgreSQL, MySQL, MariaDB and SQLite and provides relationship fields and uploads. Those differences describe these versions; the linked sources let you reassess them as the projects change.

## Why it works this way

Halogen uses Rust's types to connect a resource's columns, fields, policies and actions. Its renderer consumes a versioned schema rather than sharing server-side UI state. That gives a single-page panel and shared Rust and TypeScript props, at the cost of compilation and a frontend build for custom components.

Performance requires measurement of your own workload. Halogen's [benchmark](../core-concepts/performance.md) measures its reference app on every supported engine. CI compares requests with a baseline and defined tolerances. It does not measure Filament or the other crates, so it establishes no speed ranking between them.

## Sources

The comparison was checked on 2026-12-09. Filament links pin source commits; crate links pin the published README version. Dependency versions come from the published manifests: [laravel-rust-admin](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/Cargo.toml), [navis](https://docs.rs/crate/navis/0.2.0/source/Cargo.toml), [laravel-admin](https://docs.rs/crate/laravel-admin/0.1.0/source/Cargo.toml) and [larakit](https://docs.rs/crate/larakit/0.5.3/source/Cargo.toml).

- Filament `6.x`: `b49192be4df782a596381f4437e0b711f5efc7f1` for the API and documentation; `78beda3667584168a3b597baacfacc62893950bb` for packages and locale directories.
- Filament `5.x`: `ff8e36899170d6504dcf7293c658af182557c215` for its Rust implementation and cross-language specification.
- Filament's Inertia experiment: `1efcefcb1c7506f42b09d37d3aae7df3e0f7b977`, plus the two linked pull requests and discussion.
- Published crates: laravel-rust-admin 0.1.1, navis 0.2.0, laravel-admin 0.1.0 and larakit 0.5.3.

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
