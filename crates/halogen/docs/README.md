# Halogen documentation

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com). You declare a panel's resources and pages in Rust, with fluent builders bound to your models' typed columns. The builders produce a versioned JSON schema, which reaches the browser as Inertia props, and the panel's renderer draws it there. Halogen's renderer is React: the `halogen-react` crate embeds its prebuilt bundle, so your application serves the panel from its own binary.

This guide ships inside the `halogen` crate. The copy in your Cargo registry is therefore always the one for the version your application compiles against.

## Getting started

- [Installation](installation.md): adding Halogen and its renderer to an application, installing the panel and the policy that lets users in, writing a first resource, and the generators that write resources, pages, widgets, components, actions, themes and plugins from templates you can customize.
- [Resources](resources.md): the `#[halogen::resource]` macro, the policy that authorizes it, query scopes, hooks, View pages, stale saves, transactions and write events, relation managers, imports and exports, and links to a resource's pages.
- [Panel configuration](panel.md): the renderer, branding, themes and icons, navigation and layout, the command palette and keyboard shortcuts, languages and time zones, the auth pages, requests and writes, error pages and breadcrumbs, the dashboard and its widgets, schema pages, realtime and database notifications.

## Building blocks

- [Fields](fields.md): the form fields, their validation, conditions, live updates and layouts, and the rich text that several people write together.
- [Columns](columns.md): the table's columns, with search, sorting, pagination, tabs and row selection.
- [Filters](filters.md): the table's filters and their layout.
- [Actions](actions.md): record, bulk, resource, page, user menu, URL and form actions, their modals and results, rate limits and the built-in actions.
- [Entries](entries.md): the read-only entries of View pages, action modals and forms.
- [Plugins](plugins.md): plugins, asset modules, render hooks, and custom fields, columns, entries and pages, written for the panel's renderer or as custom elements that every renderer hosts.
- [Renderers](renderers.md): what a renderer is, how a panel chooses one, the contract that every renderer keeps, what it hosts, and the conformance suite that proves it complete.

## Working together

- [Discussions](discussions.md): threads about a record or a page beside it, with replies, Markdown and mentions that notify only the people who may read what the thread is about.
- [Activity log](activity-log.md): who did what to which record and when, with the fields each write changed, a record's timeline and the panel's Activity page.
- [AI access](ai-access.md): AI clients that work in the panel as its users, through personal access tokens, OAuth or the organization's identity provider, within scopes that never widen what the user may do.

## Running a panel

- [Security](security.md): what the panel protects by default, and what remains your application's job.
- [Testing](testing.md): feature tests of a panel with `halogen::testing`, and the boot check.
- [Deployment](deployment.md): what a panel adds to your application's deploy, from checking a release with `halogen:doctor` to caching, compression, queue workers and files.
- [Upgrade guide](upgrade.md): what to change for each minor version.
- [Version support](version-support.md): which versions get fixes, how the crates and the npm packages share one version, and what the schema's version promises.

## The project

- [Contributing](contributing.md): the repository, its checks and its conventions.
- [Halogen and its alternatives](positioning.md): how Halogen compares with Filament 6 and with the `laravel-rust-admin` crate, how its panel performs at a million rows, and what it doesn't have yet.

## About the examples

The examples come from [The Forge](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md), Halogen's reference app: a software magazine whose editors, writers and moderators run its newsroom, events and audience from a panel that `halogen-react` draws. CI compiles every Rust sample of this guide as a doctest of The Forge. A line that starts with `# ` belongs to the doctest's setup, which rustdoc hides and a Markdown viewer shows: `# use app::*;` gives the sample The Forge's models as `crate::models`, where your own application has its own.
