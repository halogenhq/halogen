# Halogen and its alternatives

- [Introduction](#introduction)
- [laravel-rust-admin](#laravel-rust-admin)
- [Filament 6](#filament-6)
- [Filament's Inertia pages](#filaments-inertia-pages)
- [What Halogen doesn't have yet](#what-halogen-doesnt-have-yet)
- [Sources](#sources)

## Introduction

Halogen is "Filament, but type-safe and a real SPA", for applications written in Laravel for Rust. This page compares it with the other admin panel crate for Laravel for Rust, and with Filament, whose vocabulary Halogen takes. Every claim about another project cites its source, pinned to the version read on 2026-12-04: `laravel-rust-admin` 0.1.1, the latest release on crates.io; Filament's `6.x` branch at commit `b49192b`, which has no release yet; and Filament's `feat/inertia-pages` branch at commit `1efcefc`, the last commit of its pull request.

## laravel-rust-admin

[`laravel-rust-admin`](https://github.com/n7olkachev/laravel-rust-admin) 0.1.1 is an admin panel for Laravel for Rust, published on crates.io on 2026-12-02. The comparison rests on its README and source as published, which call it "early work, and the API will change" ([README:56][lra-readme]).

| | laravel-rust-admin 0.1.1 | Halogen |
|---|---|---|
| Laravel for Rust | `laravel-rust` 0.1 ([Cargo.toml:63-66][lra-cargo]), "only run on SQLite so far" ([README:56][lra-readme]) | 0.2.0 or later, below 0.3, tested on PostgreSQL, MySQL, MariaDB and SQLite ([Installation](installation.md#requirements)) |
| Framework API | Calls `laravel::model::__query` and `__delete`, which Laravel for Rust exports but doesn't document ([src/model.rs][lra-model], [README:290][lra-readme]) | Documented API only; the macros generate typed code in your crate ([Resources](resources.md)) |
| Columns and fields | Named by strings, as `Column::text("number")` and `Field::select("status")` ([README:187, 213][lra-readme]) | Typed columns, as `TextColumn::new(Post::title)`: a wrong column or type fails to compile ([Fields](fields.md)) |
| What a save may write | The `#[laravel::input]` structs that a resource names ([README:117][lra-readme]) | The form's fields, validated and written through the model's setters ([Fields](fields.md#validation)) |
| Authorization | Every `authorize_*` method allows everything until you override it ([README:250][lra-readme], [src/resource.rs:268-310][lra-resource]) | The policy's `view_any`, `create`, `update` and `delete` are required: a missing one is a compile error ([Resources](resources.md#authorization)) |
| Panel access | A panel without middleware or an `authorize` gate answers in `local` and `testing` only ([README:152][lra-readme]) | A policy method that `Panel::new` requires, and a login page of its own ([Installation](installation.md#who-may-enter-the-panel)) |
| Frontend types | The app's types "mirror the Rust types in `src/protocol.rs` by hand" ([README:286][lra-readme]) | Generated from the schema's Rust types, and from ts-rs for your components ([Plugins](plugins.md)) |
| Relationships | "A form can't choose a related record" ([README:319][lra-readme]) | Relationship selects, relationship columns, filters and entries, and relation managers |
| Files | "No file uploads" ([README:320][lra-readme]) | `FileUpload` and the rich editor's images, with signed private files ([Fields](fields.md#files-and-rich-content)) |
| Languages | "English only" ([README:324][lra-readme]) | English built in; your application adds any locale's messages, chosen per request ([Panel configuration](panel.md#languages)) |
| Selection | "the rows on the current page, not every row that matches" ([README:322][lra-readme]) | The page, or every record the list matches, capped ([Columns](columns.md#rows-and-selection)) |

Both embed a prebuilt frontend in the crate, so neither needs Node in the host ([README:12][lra-readme]). laravel-rust-admin derives a resource from a model's fields with `#[derive(AdminResource)]`, while Halogen generates a starting resource with `make:halogen-resource --generate`, which you then edit as code.

## Filament 6

Filament 6 is an unreleased hardening release of Filament on Livewire 4: its `6.x` branch requires PHP 8.3 and Livewire 4.4.9 or later ([composer.json:6, 20][f6-composer]) and Laravel 12 or later ([upgrade guide:11][f6-upgrade]). Halogen reuses its names for the concepts the two share, written in Rust's form.

| | Filament 6 | Halogen |
|---|---|---|
| Rendering | "Built on Livewire, Alpine.js, and Tailwind CSS", as a server-driven UI ([introduction:14][f6-intro]). `spa()` makes the server-rendered panel feel like a single-page application through Livewire's `wire:navigate` ([panel configuration:181][f6-panel]) | One Inertia app: every page, resource CRUD included, is a React page of the bundle, which the schema in its props drives |
| Columns and fields | Named by strings, as `TextInput::make('name')` ([resources:147][f6-resources]) | Typed columns, so a field on a column that doesn't exist, or of a type it can't edit, fails to compile ([Fields](fields.md)) |
| Client-side conditions | `visibleJs` and `hiddenJs` take JavaScript that the browser evaluates with `eval()` ([CanBeHidden.php:209-223][f6-hidden]) | Typed conditions, as `field(Post::published).is_true()`, which the browser interprets and the server evaluates again ([Fields](fields.md#conditions)) |
| Content Security Policy | `script-src` still needs `'unsafe-eval'` for Alpine.js and Livewire, and Filament has no strict `style-src` ([security:516][f6-security]) | A nonce-based `script-src` without `'unsafe-eval'` or `'unsafe-inline'`, on every response, a nonce-based `style-src-elem`, with `'unsafe-inline'` on `style` attributes alone, and violation reports to the panel ([Security](security.md#content-security-policy)) |
| A missing policy method | Allows the operation, unless strict authorization mode is on ([resources:666][f6-resources]) | A compile error that names it ([Resources](resources.md#authorization)) |
| Bulk delete | Checks `deleteAny()` once, unless `authorizeIndividualRecords()` ([resources:660][f6-resources]) | Checks `delete` on each selected record, and skips those it denies ([Actions](actions.md#bulk-actions)) |
| Safe defaults | Filament 6 adds file-path tamper protection, spreadsheet formula protection and processing caps ([upgrade guide:112-160][f6-upgrade]) | The same protections, with no opt-out for file paths, and a selection cap of 1,000 rather than 10,000 ([Security](security.md)) |
| Custom components | Custom fields in JavaScript, React, Vue or Svelte, whose "PHP signatures are not automatically translated into TypeScript" ([custom fields:702][f6-custom]) | React components whose props are a Rust struct that ts-rs exports, so the server and the component share one type ([Plugins](plugins.md#custom-fields-columns-and-entries)) |
| Deployment | `filament:optimize` caches the components and Blade icons, and `filament:upgrade` in `post-autoload-dump` keeps the assets current ([deployment:27-30, 77][f6-deploy]) | One binary: no asset step and nothing to cache ([Deployment](deployment.md)) |
| Tests | Livewire component tests, as `livewire(ListUsers::class)` ([testing:9][f6-testing]) | HTTP feature tests through the panel's routes, with typed requests and input ([Testing](testing.md)) |
| Coding agents | An Agent Skill for Laravel Boost ([AI-assisted development:9][f6-ai]) | An agent skill that `halogen:install --agents` writes, which reads these pages as they ship with your version ([Installation](installation.md#coding-agents)) |

## Filament's Inertia pages

Filament's Inertia work is the closest it has come to a single-page panel. The `feat/inertia-pages` branch added an optional `InertiaPlugin` that renders React, Vue or Svelte pages inside the content area of Filament's custom pages, while Livewire keeps the panel's shell and navigation ([custom pages:23-25][fip-pages]):

- It rejects resource pages, which "depend on the Livewire record lifecycle" ([InteractsWithInertia.php:45][fip-interacts], [custom pages:63][fip-pages]).
- It needs the host's own Inertia, adapter, Vite plugin and Node packages ([custom pages:29-43][fip-pages]), and "the unreleased Inertia `externalNavigation` APIs" ([custom pages:45-47][fip-pages]).
- A partial reload updates the page's props but not the address bar or the history ([custom pages:329][fip-pages]).

Its pull request, [filamentphp/filament#20504][fip-pr], was closed without being merged on 2026-12-02, as was the Inertia change it waited on, [inertiajs/inertia#3259][inertia-pr]. The discussion that the pull request links says that custom fields, schema components and widgets in JavaScript ship in Filament's next minor release, independently of Inertia, and that whether JavaScript pages ship "or what shape the integration will take" isn't decided ([discussion #20644][fip-discussion]).

Halogen's whole panel is one Inertia app: the resources' list, create, edit and View pages, the auth pages and your [custom pages](plugins.md#custom-pages). A panel without custom components needs no Node in the host.

## What Halogen doesn't have yet

Filament has years of features, plugins and users behind it. Halogen has no release yet, and until its first one any change may break your code. That release waits for the whole [roadmap](https://github.com/halogenhq/halogen/blob/main/docs/roadmap/README.md), which still has to build, among others:

- global search, multi-factor authentication, several panels and tenancy;
- inline editing in tables, reorderable records, soft deletes and undo;
- realtime updates, saved table views and an activity log of every write;
- Halogen's own design system, in the Precision direction.

## Sources

Read on 2026-12-04.

- laravel-rust-admin 0.1.1, as published on crates.io: [README.md][lra-readme], [Cargo.toml][lra-cargo], [src/model.rs][lra-model], [src/resource.rs][lra-resource].
- Filament `6.x` at `b49192be4df782a596381f4437e0b711f5efc7f1`: [composer.json][f6-composer], [docs/01-introduction/01-overview.md][f6-intro], [docs/01-introduction/03-ai.md][f6-ai], [docs/03-resources/01-overview.md][f6-resources], [docs/05-panel-configuration.md][f6-panel], [docs/09-advanced/06-security.md][f6-security], [docs/10-testing/01-overview.md][f6-testing], [docs/13-deployment.md][f6-deploy], [docs/14-upgrade-guide.md][f6-upgrade], [packages/forms/docs/22-custom-fields.md][f6-custom], [packages/schemas/src/Components/Concerns/CanBeHidden.php][f6-hidden].
- Filament `feat/inertia-pages` at `1efcefcb1c7506f42b09d37d3aae7df3e0f7b977`: [docs/06-navigation/02-custom-pages.md][fip-pages], [packages/panels/src/Pages/Concerns/InteractsWithInertia.php][fip-interacts]; [pull request #20504][fip-pr] and [discussion #20644][fip-discussion].
- Inertia: [pull request #3259][inertia-pr].

[lra-readme]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/README.md
[lra-cargo]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/Cargo.toml
[lra-model]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/src/model.rs
[lra-resource]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/src/resource.rs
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
[fip-pages]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/docs/06-navigation/02-custom-pages.md
[fip-interacts]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/packages/panels/src/Pages/Concerns/InteractsWithInertia.php
[fip-pr]: https://github.com/filamentphp/filament/pull/20504
[fip-discussion]: https://github.com/filamentphp/filament/discussions/20644
[inertia-pr]: https://github.com/inertiajs/inertia/pull/3259
