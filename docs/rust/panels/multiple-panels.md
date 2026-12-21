---
title: "Run several panels"
description: Register separate typed panels, reuse resources and build URLs to the intended panel.
type: how-to
related:
  - users-and-access/tenancy
  - actions/placing-actions
  - pages/custom-pages
  - testing/pages-and-widgets
  - users-and-access
prerequisites:
  - panels
filament: Panel
---

Open Orders directly at `/warehouse` for packers and keep the dashboard at `/admin` for the office. The two [panels](index.md) can share resource types while choosing their own home pages, navigation and entry rules.

## Declare the second panel

Implement `PanelId` for `Warehouse` and set its ID to `warehouse`. The module defines a `WarehousePolicy` that admits both team roles. Its `panel()` returns `Panel<User, Warehouse>` with top navigation and an order list as its home.

::include[../../../rust/examples/shop/src/warehouse/mod.rs#panels/multiple-panels/1]{meta='title="src/warehouse/mod.rs"'}

Add both providers in `src/app.rs` with `providers.add(admin::panel())` and `providers.add(warehouse::panel())`. Each panel needs its own [related resources](../reference/boot-resources.md#relationships). With Shop's full Orders definition, also register order items for the Items manager, products for those items, and categories and tags for products.

Reusing Orders keeps its query. To show only orders awaiting packing, put that restriction in the resource query.

Call `id::<Warehouse>()` immediately after constructing the panel. Pages, login pages, plugins and boot callbacks bind to the identity you selected. Adding a plugin first fails boot.

```text
`.id::<Warehouse>()` comes right after `Panel::new`, but its plugins came before it, bound to the panel `admin`: call `.id` first
```

## Generate its module

To have the generator write the module and register its provider, run the panel command.

```shell
laravel make:halogen-panel Warehouse
```

Choose the access rule and add the resources to the generated panel. The page generator accepts `--panel Warehouse` to put pages in `src/warehouse/pages/`.

## Build links to the destination panel

Import `crate::warehouse::Warehouse` in the admin panel and add **Packing table** to Sales. The item's `url_with` callback uses the same destination as the warehouse's `home_url_with` callback.

::include[../../../rust/examples/shop/docs/panels/src/multiple_panels.rs#panels/multiple-panels/4]{meta='title="src/admin/mod.rs"'}

`OrderResource::url_in::<Warehouse>(ResourcePage::Index)` checks the identity type at compilation. Register Orders in the destination panel so the link resolves. A resource's plain `url` targets `Admin`. Built-in save redirects stay in the serving panel.

The container holds each panel separately. Inject `Panel<User, Warehouse>` when a handler needs the warehouse configuration.

## Mount a panel on a domain

To move the warehouse to the root of its own host, replace the beginning of the builder. Continue with the renderer and resource registrations after `path`.

::include[../../../rust/examples/shop/docs/panels/src/multiple_panels.rs#panels/multiple-panels/5]{meta='title="src/warehouse/mod.rs"'}

Pass a host to `domain`. A scheme or path fails the boot check.

```text
its domain `https://warehouse.example.com` isn't a host, such as `write.example.com`
```

Cross-origin links load a full document. Configure trusted hosts and the session cookie domain when the same login needs to reach both hosts.

## Configure a shared page per panel

Use `page_with` for a panel-specific registration of `ShippingRatesPage`. The warehouse uses the slug `rates` and the label **Rates** and removes the usual navigation group.

::include[../../../rust/examples/shop/docs/panels/src/multiple_panels.rs#panels/multiple-panels/7]{meta='title="src/warehouse/mod.rs"'}

The page keeps its policy in both panels. Use `custom_page_with` for a [custom page](../pages/custom-pages.md). A home dashboard can't share the panel root with a destination set by `home_url` or `home_url_with`.

## Use the active panel in application code

Use `halogen::is_panel` in shared code to identify the panel that served a request or dispatched a job. The `shipped_message(&Order) -> String` helper adds the shipping country in its warehouse branch.

::include[../../../rust/examples/shop/docs/panels/src/multiple_panels.rs#panels/multiple-panels/8]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

When using the warehouse module above, import its `crate::warehouse::Warehouse` in place of the helper's local type and `PanelId` implementation. The check compares the Rust types. Giving two different types the same `ID` won't make the warehouse branch run.

Use [action placement](../actions/placing-actions.md) to offer an action in one panel. Its policy still decides who can run it.

## See also

- **How-to** [Set up a tenant-aware panel](../../users-and-access/tenancy.md#set-up)
- **Reference** [Panel configuration](configuration.md)
- **Testing** [Test pages and widgets](../testing/pages-and-widgets.md)
