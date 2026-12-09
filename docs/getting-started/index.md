---
title: Introduction
description: Halogen is an admin panel framework for Laravel for Rust, in the spirit of Filament: typed Rust builders, served as a single-page app.
type: concept
related:
  - getting-started/installation
  - tutorial/index
  - getting-started/quickstart
  - getting-started/coming-from-filament
  - core-concepts/index
---

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com). You describe your back office in Rust, with builders bound to your models' typed columns, and Halogen serves it as a single-page app: lists, forms, actions and dashboards, behind your policies, in light and dark mode. A mistake that Filament finds when a page loads, such as a field on a column that doesn't exist, fails `cargo check` here.

![Shop's orders list, with a tab for each status, a search, colored status badges, a Mark as shipped button on each open order, and pagination](../../art/orders-light.webp)

## What a panel looks like

A resource gives a model its pages: a list, a create page, an edit page and a View page. This is Shop's resource for its customers, from the store that these docs are written over:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(model = Customer, policy = CustomerPolicy, record_title_attribute = Customer::name)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name).description(Customer::email).sortable().searchable(),
            TextColumn::count(Customer::orders).label("Orders").sortable(),
        ))
    }
}
# fn main() {}
```

The policy authorizes every read and every write, and a policy that lacks a method doesn't compile. Each field writes its column through the model's setters, so your model's events run. The builders produce a versioned JSON schema, which reaches the browser as Inertia props, and the panel's renderer draws it. Halogen's renderer is React, from the `halogen-react` crate, which embeds its prebuilt bundle, so your binary serves the whole panel with no Node, no Vite config and no frontend code of yours.

## Who these docs are for

- **Rust developers** who need a back office for a Laravel for Rust app. You don't need to know Laravel, Filament or React. [Halogen for Rust developers](new-to-laravel.md) gives the background.
- **Filament developers** who want the same ideas in Rust. Halogen keeps Filament's names for shared concepts, in Rust form. [Halogen for Filament developers](coming-from-filament.md) maps what carries over and what changes.
- **Coding agents**, which read the same pages as Markdown. [Building with coding agents](coding-agents.md) shows how to give an agent the docs of the version you build with.

## How the docs are organised

- **Getting started**, this section: installation, a quickstart and the pages for each kind of reader.
- **[Tutorial](../tutorial/index.md)**: build Shop, a store's admin panel, from a new app to a release.
- **[Core concepts](../core-concepts/index.md)**: how Halogen works and why, from the schema to the life of a write.
- **One section per area**: [Resources](../resources/index.md), [Forms](../forms/index.md), [Tables](../tables/index.md), [Infolists](../infolists/index.md), [Actions](../actions/index.md), [Dashboards and widgets](../dashboards-and-widgets/index.md), [Notifications](../notifications/toasts.md), [Panels](../panels/index.md), [Users and access](../users-and-access/index.md), [Realtime and collaboration](../realtime-and-collaboration/index.md), [AI and APIs](../ai-and-apis/index.md) and [Extending Halogen](../extending/index.md). Each opens with an overview, then how-to guides, then a reference page per component.
- **[Testing](../testing/index.md)** and **[Production](../production/deployment.md)**: proving a panel works, and running it.
- **[Reference](../reference/index.md)**: commands, configuration, boot errors, events, routes, the schema and the Filament map.

Every Rust sample compiles against Shop in CI, so what you copy builds with the version these docs describe.

## Where to start

- **Learn it by building:** the [Tutorial](../tutorial/index.md) builds Shop in nine chapters.
- **Get one resource running:** the [Quickstart](quickstart.md) takes 15 minutes, after [Installation](installation.md).
- **Know Filament already:** read [Halogen for Filament developers](coming-from-filament.md), then keep [Filament to Halogen](../reference/filament-map.md) open.

## Getting started

- [Installation](installation.md): add Halogen to a Laravel for Rust app and log in to its panel.
- [Quickstart](quickstart.md): a products resource with a form, a table, a policy and a passing test.
- [Halogen for Filament developers](coming-from-filament.md): what carries over from Filament and what changes.
- [Halogen for Rust developers](new-to-laravel.md): what Laravel for Rust gives a panel, and what to read first.
- [Building with coding agents](coding-agents.md): the agent skill, the docs for your version, and the development MCP server.
- [Shop and The Forge](example-apps.md): the two apps to read for a feature in place.
