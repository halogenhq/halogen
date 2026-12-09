---
title: Halogen and its alternatives
description: How Halogen compares with Filament 6, Filament's Inertia experiment and the other admin crates for Laravel for Rust, with sources, including where Filament leads.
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

Halogen is an admin panel framework for Laravel for Rust, in the spirit of Filament: resources declared in Rust with typed builders, drawn by a single-page app. If you're choosing a panel for a Laravel for Rust application, or weighing Rust against Filament on PHP, this page sets Halogen beside the projects you're most likely to compare it with. Every claim about another project cites its source, at the version and date the Sources section names.

## Filament 6

Filament 6 is a hardening release of Filament on Livewire 4, in development on its `6.x` branch. It requires PHP 8.3, Livewire 4.4.9 or later ([composer.json:6, 20][f6-composer]) and Laravel 12 or later ([upgrade guide:11][f6-upgrade]). Wherever the two projects share a concept, Halogen uses Filament's name for it, in the form Rust gives it ([Filament to Halogen](../reference/filament-map.md)).

| | Filament 6 | Halogen |
|---|---|---|
| Rendering | "Built on Livewire, Alpine.js, and Tailwind CSS", a UI the server drives ([introduction:14][f6-intro]). `spa()` makes the server-rendered panel feel like a single-page app through Livewire's `wire:navigate` ([panel configuration:181][f6-panel]) | One Inertia app. Every page, each resource's list, create, edit and View page included, is a page of the renderer's bundle, driven by the schema in its props. The panel picks its renderer by type, React through `halogen-react`, and the schema names no frontend framework ([Renderers](../extending/renderers.md)) |
| Columns and fields | Named by strings, as `TextInput::make('name')` ([resources:147][f6-resources]) | Bound to typed columns, as `TextInput::new(Product::name)`, so a field on a column that doesn't exist, or of a type it can't edit, fails to compile ([What the compiler and the boot check catch](../core-concepts/type-safety.md)) |
| Client-side conditions | `visibleJs` and `hiddenJs` take JavaScript, which the browser runs through `eval()` ([CanBeHidden.php:209-223][f6-hidden]) | Typed conditions, as `field(Order::status).eq(OrderStatus::Shipped)`, which the browser interprets and the server evaluates again ([Show and hide fields](../forms/conditions.md)) |
| Content Security Policy | `script-src` needs `'unsafe-eval'` for Alpine.js and Livewire, and `style-src` has no strict form ([security:516][f6-security]) | On every response: a `script-src` built on a nonce, with neither `'unsafe-eval'` nor `'unsafe-inline'`, a `style-src-elem` built on a nonce, and violation reports sent to the panel ([Content Security Policy](../production/csp.md)) |
| A missing policy method | Allows the operation, unless strict authorization mode is on ([resources:666][f6-resources]) | Fails to compile, naming the method ([Authorization](../core-concepts/authorization.md)) |
| Bulk delete | Checks `deleteAny()` once, unless `authorizeIndividualRecords()` is used ([resources:660][f6-resources]) | Checks `delete` on each selected record and skips the records it denies ([Act on many records](../actions/bulk-actions.md)) |
| Safe defaults | Protection against tampered file paths and spreadsheet formulas, and caps on processing ([upgrade guide:112-160][f6-upgrade]) | The same protections, with no way to turn off the one for file paths, and a bulk action capped at 1,000 records rather than 10,000 ([Security](../production/security.md)) |
| Custom components | Custom fields in JavaScript, React, Vue or Svelte, whose "PHP signatures are not automatically translated into TypeScript" ([custom fields:702][f6-custom]) | Components of the panel's renderer, or standard custom elements that every renderer hosts. Either way the props are a Rust struct that ts-rs exports, so the server and the component share one type ([Custom components](../extending/custom-components.md)) |
| Deployment | `filament:optimize` caches the components and the Blade icons, and `filament:upgrade` in `post-autoload-dump` keeps the assets current ([deployment:27-30, 77][f6-deploy]) | One binary, with no asset step and nothing to cache ([Deploy a panel](../production/deployment.md)) |
| Tests | Livewire component tests, as `livewire(ListUsers::class)` ([testing:9][f6-testing]) | HTTP feature tests through the panel's routes, with typed requests and typed input ([Testing](../testing/index.md)) |
| Agents | An Agent Skill for Laravel Boost ([AI-assisted development:9][f6-ai]) | An agent skill that `halogen:install --agents` writes, and an MCP server in each panel that agents reach under the user's policies ([AI and APIs](../ai-and-apis/index.md)) |

## Where Filament leads

Filament is the more established choice, and in some ways the better one:

- **Years of releases and users.** Filament has five major versions on Packagist ([filament/filament][f-packagist]). Halogen's first release, 0.1.0, came out on 2026-12-08, and before 1.0 a minor release may break your code ([Version support](versions.md)).
- **An ecosystem.** Filament lists community plugins in a [directory of its own][f-plugins], and its `6.x` branch ships first-party plugins for Spatie's media library, settings and tags ([packages][f6-packages]). Halogen's plugins are typed crates, and there are few so far.
- **Languages.** Filament's panels package ships translations for 65 locales ([lang][f6-lang]). Halogen ships its messages in English; your application adds a catalog for each other locale, and the panel picks one per request ([Translate a panel](../panels/languages.md)).
- **No build for a custom view.** A custom field in Filament can be a Blade view with Alpine.js. In Halogen, a component of your own is TypeScript that an [asset module](../extending/asset-modules.md) builds with Vite.
- **Feedback while you work.** PHP reloads a changed resource on the next request. A change to a Halogen resource recompiles your crate, which takes longer than a page refresh, in exchange for the errors the compiler finds before a request runs.
- **One renderer.** React is Halogen's only renderer. The [renderer contract](../extending/renderer-contract.md) and its conformance suite let another frontend stack join as a crate and an npm package without a change to `halogen`, and a component that must run under every renderer is written as a [custom element](../extending/custom-elements.md).

## Filament's Inertia pages

Filament's Inertia work was its closest approach to a single-page panel. The `feat/inertia-pages` branch added an optional `InertiaPlugin`, which rendered React, Vue or Svelte pages in the content area of Filament's custom pages, while Livewire went on drawing the panel's shell and navigation ([custom pages:23-25][fip-pages]). The branch had three limits:

- It couldn't reach resource pages, since they "depend on the Livewire record lifecycle" ([InteractsWithInertia.php:45][fip-interacts], [custom pages:63][fip-pages]).
- The host brought its own Inertia, adapter, Vite plugin and Node packages ([custom pages:29-43][fip-pages]), and needed "the unreleased Inertia `externalNavigation` APIs" ([custom pages:45-47][fip-pages]).
- A partial reload changed the page's props but neither the address bar nor the history ([custom pages:329][fip-pages]).

Its pull request, [filamentphp/filament#20504][fip-pr], was closed unmerged on 2026-12-02, with the Inertia change it relied on, [inertiajs/inertia#3259][inertia-pr]. The discussion it links says that custom fields, schema components and widgets written in JavaScript ship in Filament's next minor release, apart from Inertia, and leaves open whether JavaScript pages ship at all, "or what shape the integration will take" ([discussion #20644][fip-discussion]).

Halogen's whole panel is one Inertia app: every resource page, the authentication and account pages, and your [custom pages](../panels/custom-pages.md), whose header holds the same typed actions as a schema page's. The renderer's bundle carries its own Inertia adapter, so a panel without components of your own needs no Node in your application.

## Filament for Rust

Filament's monorepo holds a Rust implementation, `filament-rust`, under `rust/filament` ([Cargo.toml][fr-cargo]). Its README calls it "experimental. Until 1.0, every 0.x release may contain breaking changes" ([README:4][fr-readme]). On crates.io, `filament-rust` is a 0.1.0-alpha.1 placeholder described as "Under development; not ready for use" ([crates.io][fr-crate]).

| | Filament for Rust 0.1.0 | Halogen |
|---|---|---|
| Laravel for Rust | 0.2 ([Cargo.toml:27][fr-cargo]) | 0.3 |
| Rendering | React through Inertia, with its components in `@filament-hq/ui` ([overview][fr-overview]) | React through Inertia, with the schema naming no framework, so another renderer can draw it |
| Fields | Named by strings, as `TextInput::new("site_name")` ([overview][fr-overview]) | Bound to typed columns, as `TextInput::new(Product::name)` |
| What its docs cover | Panels, pages, schemas, forms and authorizing users ([docs][fr-docs]) | Panels, pages and forms, and resources, tables, actions, widgets, tenancy, accounts and realtime |

Beside it, Filament keeps a draft specification that "describes the concepts and behavior shared by PHP, Rust, Go, and future implementations". It is "a conceptual contract, not a common backend API or serialized format", and "not a feature-completeness claim" for any implementation ([specification README:5, 9][f-spec]). Halogen covers what the specification asks of its first scope, in Halogen's own Rust-first API ([Halogen for Filament developers](../getting-started/coming-from-filament.md)).

## Admin crates for Laravel for Rust

Several crates offer an admin panel for Laravel for Rust. The table reads each one's crates.io page and README:

| Crate | Version | Laravel for Rust | Frontend | Columns and fields |
|---|---|---|---|---|
| [`laravel-rust-admin`][lra-crate] | 0.1.1 | 0.1 | Prebuilt in the crate | Named by strings ([README:187, 213][lra-readme]) |
| [`navis`][navis-crate] | 0.1.2 | 0.2 | Server-rendered with htmx, "no front-end build" ([README][navis-readme]) | Typed model columns, as `Post::title` ([README][navis-readme]) |
| [`laravel-admin`][la-crate] | 0.1.0 | 0.2 | Inertia and React ([README][la-readme]) | Typed builders named by strings, as `make("title")` ([README][la-readme]) |
| [`larakit`][larakit-crate] | 0.5.3 | 0.3 | Inertia, drawn by your app's React with `@larakit/react` ([README][larakit-readme]) | A string key and label with a typed closure ([README][larakit-readme]) |
| `halogen` | 0.1.0 | 0.3 | One Inertia app, drawn by a renderer whose bundle a crate embeds | Bound to typed columns |

Each of them describes itself as early: laravel-rust-admin as "early work, and the API will change" ([README:56][lra-readme]), navis as an "Early release" ([README][navis-readme]), laravel-admin's "API may change between minor versions" ([README][la-readme]), and larakit is "before 1.0" ([README][larakit-readme]).

### laravel-rust-admin

laravel-rust-admin, published on 2026-12-02, is the one this page compares in depth:

| | laravel-rust-admin 0.1.1 | Halogen |
|---|---|---|
| Databases | "only run on SQLite so far" ([README:56][lra-readme]) | PostgreSQL, MySQL, MariaDB and SQLite, each tested in CI ([Version support](versions.md#databases)) |
| Framework API | Calls `laravel::model::__query` and `__delete`, which Laravel for Rust exports but doesn't document ([src/model.rs][lra-model], [README:290][lra-readme]) | The documented API alone, with macros that generate typed code inside your crate |
| What a save may write | The `#[laravel::input]` structs a resource names ([README:117][lra-readme]) | The form's fields, once validated, written through the model's setters ([Validate input](../forms/validation.md)) |
| Authorization | Every `authorize_*` method allows everything unless overridden ([README:250][lra-readme], [src/resource.rs:268-310][lra-resource]) | The policy implements `view_any`, `create`, `update` and `delete`, and a missing one fails to compile ([Authorize a resource](../resources/authorization.md)) |
| Panel access | A panel without middleware and without an `authorize` gate answers only in `local` and `testing` ([README:152][lra-readme]) | A policy method, which `Panel::new` takes, and a login page of the panel's own ([Panel access](../users-and-access/panel-access.md)) |
| Frontend types | The app's types "mirror the Rust types in `src/protocol.rs` by hand" ([README:286][lra-readme]) | Generated into `@halogenhq/core` from the Rust types of the schema and of every page's props |
| Relationships | "A form can't choose a related record" ([README:319][lra-readme]) | Relationship selects, columns, filters and entries, and relation managers ([Relation managers](../resources/relation-managers.md)) |
| Files | "No file uploads" ([README:320][lra-readme]) | `FileUpload`, and images in the rich editor, with private files served through signed URLs ([`FileUpload`](../forms/file-upload.md)) |
| Languages | "English only" ([README:324][lra-readme]) | English, and every locale whose messages your application adds, chosen per request |
| Selection | "the rows on the current page, not every row that matches" ([README:322][lra-readme]) | The rows ticked across pages, or every record the list matches apart from the rows unticked, up to a cap |

Neither needs Node in your application, since both ship their frontend prebuilt inside a crate ([README:12][lra-readme]). They differ in how a resource begins: laravel-rust-admin derives one from a model's fields with `#[derive(AdminResource)]`, while `make:halogen-resource --generate` writes a first draft of a Halogen resource as code, which you go on to edit like the rest of your application.

## Performance

Halogen publishes a benchmark of The Forge, its reference app, at 10,000 and 1,000,000 rows on every engine, and CI fails a change that makes a measured request slower, heavier or chattier than `main`. The figures, what they show and how to run them are in [Performance](../core-concepts/performance.md).

## Why it works this way

Halogen exists because Laravel for Rust lets an admin panel be checked by the compiler. Filament's design follows PHP: strings name columns, closures resolve at runtime, and Livewire keeps the UI on the server. Halogen follows Rust: a column is a typed item, a policy is a trait whose missing method doesn't compile, and the panel's frontend is a separate renderer fed by a versioned schema, so it can be a single-page app without the server holding UI state.

That choice costs what [Where Filament leads](#where-filament-leads) lists: compile times, a younger ecosystem, and a build for custom components. It buys errors at compile and boot time rather than in production, a Content Security Policy without `'unsafe-eval'`, one binary to deploy, and types shared between the server and the browser.

## Sources

Read on 2026-12-04, except where a line says otherwise.

- laravel-rust-admin 0.1.1, as published on crates.io: [README.md][lra-readme], [src/model.rs][lra-model], [src/resource.rs][lra-resource].
- navis 0.1.2, laravel-admin 0.1.0 and larakit 0.5.3, as published on crates.io, read on 2026-12-09: [navis README][navis-readme], [laravel-admin README][la-readme], [larakit README][larakit-readme], and each crate's dependencies on crates.io.
- Filament `6.x` at `b49192be4df782a596381f4437e0b711f5efc7f1`: [composer.json][f6-composer], [docs/01-introduction/01-overview.md][f6-intro], [docs/01-introduction/03-ai.md][f6-ai], [docs/03-resources/01-overview.md][f6-resources], [docs/05-panel-configuration.md][f6-panel], [docs/09-advanced/06-security.md][f6-security], [docs/10-testing/01-overview.md][f6-testing], [docs/13-deployment.md][f6-deploy], [docs/14-upgrade-guide.md][f6-upgrade], [packages/forms/docs/22-custom-fields.md][f6-custom], [packages/schemas/src/Components/Concerns/CanBeHidden.php][f6-hidden].
- Filament `6.x` at `78beda3667584168a3b597baacfacc62893950bb`, read on 2026-12-09: [packages][f6-packages] and [packages/panels/resources/lang][f6-lang]; [filament/filament on Packagist][f-packagist] and the [plugin directory][f-plugins].
- Filament `5.x` at `ff8e36899170d6504dcf7293c658af182557c215`, read on 2026-12-09: [specification/README.md][f-spec], [rust/filament/Cargo.toml][fr-cargo], [rust/filament/README.md][fr-readme], [rust/docs][fr-docs] and its [overview][fr-overview]; [filament-rust on crates.io][fr-crate].
- Filament `feat/inertia-pages` at `1efcefcb1c7506f42b09d37d3aae7df3e0f7b977`: [docs/06-navigation/02-custom-pages.md][fip-pages], [packages/panels/src/Pages/Concerns/InteractsWithInertia.php][fip-interacts]; [pull request #20504][fip-pr] and [discussion #20644][fip-discussion].
- Inertia: [pull request #3259][inertia-pr].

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
[navis-readme]: https://docs.rs/crate/navis/0.1.2/source/README.md
[la-crate]: https://crates.io/crates/laravel-admin
[la-readme]: https://docs.rs/crate/laravel-admin/0.1.0/source/README.md
[larakit-crate]: https://crates.io/crates/larakit
[larakit-readme]: https://docs.rs/crate/larakit/0.5.3/source/README.md
[f6-composer]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/composer.json
[f6-intro]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/01-introduction/01-overview.md
[f6-ai]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/01-introduction/03-ai.md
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
[f-packagist]: https://packagist.org/packages/filament/filament
[f-plugins]: https://filamentphp.com/plugins
[f-spec]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/specification/README.md
[fr-cargo]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/rust/filament/Cargo.toml
[fr-readme]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/rust/filament/README.md
[fr-docs]: https://github.com/filamentphp/filament/tree/ff8e36899170d6504dcf7293c658af182557c215/rust/docs
[fr-overview]: https://github.com/filamentphp/filament/blob/ff8e36899170d6504dcf7293c658af182557c215/rust/docs/01-introduction/01-overview.md
[fr-crate]: https://crates.io/crates/filament-rust
[fip-pages]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/docs/06-navigation/02-custom-pages.md
[fip-interacts]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/packages/panels/src/Pages/Concerns/InteractsWithInertia.php
[fip-pr]: https://github.com/filamentphp/filament/pull/20504
[fip-discussion]: https://github.com/filamentphp/filament/discussions/20644
[inertia-pr]: https://github.com/inertiajs/inertia/pull/3259
