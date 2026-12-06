# Halogen documentation

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com). You declare resources in Rust with fluent builders bound to your models' typed columns. The builders produce a versioned JSON schema that travels to the browser as Inertia props, and a renderer draws it there: Halogen's renderer is React, from the `halogen-react` crate, which embeds the prebuilt bundle and serves it from your binary.

These pages ship inside the `halogen` crate, so the copy in your Cargo registry always matches the version your application compiles against.

## Getting started

- [Installation](installation.md): add Halogen and its renderer to an application, install the panel and its access policy, create a first resource, and generate resources, pages, widgets, actions and plugins from templates you can customize.
- [Resources](resources.md): the `#[halogen::resource]` macro, policies, query scopes, hooks, View pages, stale saves, transactions, relation managers, imports and exports.
- [Panel configuration](panel.md): the renderer, branding and theme, navigation, layout, languages, the auth pages, requests and writes, error pages and breadcrumbs, the dashboard and its widgets, schema pages and database notifications.

## Building blocks

- [Fields](fields.md): the form fields, their validation, layouts and conditions.
- [Columns](columns.md): the table's columns, search, sorting, pagination and tabs.
- [Filters](filters.md): the table's filters.
- [Actions](actions.md): record, bulk, page, user menu and URL actions, their modals and results, and the built-in ones.
- [Entries](entries.md): the read-only entries of View pages and forms.
- [Plugins](plugins.md): plugins, asset modules, custom components and pages, written for the panel's renderer or as framework-free custom elements, and render hooks.
- [Renderers](renderers.md): what a renderer is, how a panel chooses one, the contract that every renderer meets, the custom elements it hosts, and the conformance suite that proves it complete.

## Running a panel

- [Security](security.md): what the panel protects by default and what stays your application's job.
- [Testing](testing.md): feature tests of a panel with `halogen::testing`, and the boot check.
- [Deployment](deployment.md): what a panel adds to your application's deploy, from checking a release with `halogen:doctor` to caching, compression, queue workers and files.
- [Upgrade guide](upgrade.md): the changes to make for each minor version.
- [Version support](version-support.md): which versions get fixes, how the crates and the npm packages are released together, and what the schema's version promises.

## The project

- [Contributing](contributing.md): the repository, its checks and its conventions.
- [Halogen and its alternatives](positioning.md): how Halogen compares with Filament 6 and with the `laravel-rust-admin` crate, how its panel performs at a million rows, and what it doesn't have yet.

## About the examples

Every example comes from [The Forge](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md), Halogen's reference app: a software magazine whose editors, writers and moderators run its newsroom, events and audience from a panel that `halogen-react` draws. Each Rust sample compiles in CI as a doctest of The Forge. Lines that start with `# ` are the doctest's setup, which rustdoc hides and a Markdown viewer shows: `# use app::*;` gives a sample The Forge's models as `crate::models`, as your own application has them.
