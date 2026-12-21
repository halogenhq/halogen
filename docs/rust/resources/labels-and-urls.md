---
title: Set labels, URLs and navigation
description: Set resource labels, slugs, navigation items and badges, record titles and page headings, and register one resource twice.
type: how-to
related:
  - panels/navigation
  - panels/clusters
  - resources/linking
  - panels/breadcrumbs
  - panels/languages
prerequisites:
  - resources
filament: Resource navigation
---

A [registered resource](create-a-resource.md) speaks in your team's words. You set the name of its records, the title of one record and its [route](../reference/routes.md) each on their own.

## Set the record labels

Shop lists its users as **Team** at `/admin/team`. Each user is a team member, titled by their name, and `TeamPolicy` lets admins manage the team but never delete themselves.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/1]{meta='title="src/admin/resources/team.rs"'}

The model labels word the page headings, buttons, palette commands and messages. `model_label` names one record, `plural_model_label` several and `navigation_label` the sidebar's item. Words derive what you leave out: `model_label = "team member"` alone gives the plural **team members** and the item **Team Members**, and a plural alone gives the item in title case.

A [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog) such as `ShopText::TeamMember` reads in each request's locale, and no plural derives from a translation. A catalog's singular needs its plural, and a catalog's plural needs its navigation label, or the resource doesn't compile:

```text
a model label from a catalog derives no plural: give `plural_model_label` too
a plural model label from a catalog derives no navigation label: give `navigation_label` too
```

Without labels, the model's name gives all of them.

| Model | Derived slug | Singular | Navigation |
|---|---|---|---|
| `Customer` | `customers` | customer | Customers |
| `OrderItem` | `order-items` | order item | Order Items |
| `Category` | `categories` | category | Categories |

The name splits into words before a capital that follows a lowercase letter or a digit, and before the last capital of an acronym that a lowercase letter follows. A digit stays with the word before it. The last word takes its English plural, so `Person` gives `people` and `Media` stays `media`. `HTTPLog` and `HttpLog` both give `http-logs`, so set the labels yourself to keep **HTTP** in capitals.

## Arrange navigation

The resource's arguments place its item in the sidebar.

| Argument | Controls |
|---|---|
| `navigation_icon`, `navigation_active_icon` | The icon at rest, and while one of the resource's pages is open |
| `navigation_group` | The group of the panel that the item sits in, a value of the panel's group type |
| `navigation_sort` | Its position: items with a sort come first, lowest first, and the rest keep [the panel's order](../panels/navigation.md#declare-navigation-groups) |
| `navigation_parent_item` | The resource that it sits under |
| `navigation = false` | No item, with the routes kept |

Shop puts categories under products in `Department::Catalog`. The parent opens while its child's page is open.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/3]{meta='title="src/admin/resources/categories.rs"'}

`navigation_group` takes a value of a `HasLabel` enum, never a string literal. `navigation_parent_item` and `navigation_active_icon` shape a sidebar item, so the macro refuses them beside `navigation = false` or a `cluster`, whose sub-navigation neither nests nor changes icons.

The [navigation](../panels/navigation.md) shows the item to a user whose policy allows `view_any`. Hiding the item leaves its routes in place, and the policy still authorizes them.

## Count work on the item [#show-a-badge-on-the-item]

The orders item counts the processing orders in the `async` hook `navigation_badge`. It starts from `Self::scoped_query(user)?`, so the count takes in only the orders that the user reaches. A count above zero shows as a warning badge, and `None` shows none. A resource that isn't nested receives its parent as `&()`.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/4]{meta='title="src/admin/resources/orders.rs"'}

Badges load after the page does. In a cluster, they show in its sub-navigation. A [nested resource's badge](nested-resources.md#count-records-on-the-parents-sub-navigation) takes its parent record and shows in that record's sub-navigation.

## Name individual records

`record_title_attribute` names the column that titles a record. Without it, the route key titles the record. Here an order keeps its number as its title attribute, while the `record_title` hook adds the customer's name to the title that it shows.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/5]{meta='title="src/admin/resources/orders.rs"'}

`record_title` isn't `async` and runs no query: it reads the customer that the `query` hook loads. A save can hand back an order whose relations aren't loaded, where `try_loaded()` gives `None`, so the hook titles such an order by its number.

A record's title shows in the headings of its edit and View pages, browser tabs, breadcrumbs, confirmations, toasts and global search results. A relation manager has no `record_title` hook: `#[halogen::relation_manager]` names its own `record_title_attribute`, which its attach and associate pickers search.

## Word the page headings

Each page's heading comes from a catalog message, such as `resources.pages.create.title`, over the resource's labels and the record's title. Two hooks word it yourself: here the list says when orders ship, and a shipped order's edit page says that it has left.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/6]{meta='title="src/admin/resources/orders.rs"'}

Each hook returns a `PageHeading`, and each field that it sets replaces one part of the page.

| Field of `PageHeading` | Effect |
|---|---|
| `title` | The browser title, and the heading unless `heading` is set |
| `heading` | The visible heading |
| `subheading` | A line below the heading |
| `breadcrumb` | The [last breadcrumb](../panels/breadcrumbs.md) |

A field left `None` keeps its default, and `PageHeading::default()` keeps them all. `page_heading` words the list and the create page, which load no record, and takes the page as a `RecordLessPage`: `Index` or `Create`. `record_heading` words the edit and View pages, and takes the page's `Operation`, `Edit` or `View`, with the record that the page loaded. A resource may write both. Each is `async`, runs on every visit, and takes the user and the registration's configuration, `&()` without one. A relation manager has no page of its own, and `RelationManagerHooks` has neither hook.

## Register a resource twice [#register-a-configured-resource]

One orders table serves two routes. `OrderList::All` is the default, and `OrderList::Packing` lists the processing orders at `packing-queue`, with no create page. The enum implements `ResourceConfiguration`, and the resource's `configuration` argument names it.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/7]{meta='title="src/admin/resources/orders.rs"'}

Each method of the configuration replaces one part of the resource for its registration, and `None` keeps the resource's own.

| Configuration method | Default |
|---|---|
| `slug` | The resource's URL segment |
| `model_label`, `plural_model_label` | The resource's singular and plural. A plural derives the navigation label, as on the resource |
| `navigation_label` | The resource's navigation label |
| `navigation_group`, `navigation_icon`, `navigation_sort` | The resource's group, icon and position. A registration in a cluster takes no group |
| `cluster` | The resource's cluster, whose path and sub-navigation the registration joins |
| `has_create_page` | `true`. With `false`, the list offers no creation, and Create and Store answer `404` |

`configuration = OrderList` makes `OrderList` the `Configuration` of the resource's `ResourceHooks`, which `query`, `configured_table`, `index_header_actions`, `page_heading` and `record_heading` take as their last argument. `configured_table` builds each registration's table on `table`: every order's list filters by status, and the packing queue, whose orders all wait for packing, has no filter. The panel's module registers the default with `resource`, and the packing queue with `configured_resource` over `OrderResource::with_configuration(OrderList::Packing)`.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/8]{meta='title="src/admin/mod.rs"'}

`packing_queue` links to that registration's list with `configured_url`, and `configured_url_in::<P>` does the same in another panel. `url` and `scoped_query` use the default configuration.

Each registration has its own routes and navigation item, and a save stays in the registration that it came from. The form and infolist are shared, and so are the table and the list's header actions, apart from what `configured_table` and `index_header_actions` give each registration. The first registration of the type stands for it wherever the type is named: a navigation item of the resource, a relationship's link and the global search, which shows each record once.

## Choose valid route segments

A slug is lowercase ASCII letters and digits, joined by single dashes. The macro checks derived and declared slugs, so a model named in another script needs a declared one. The boot checks again the slugs that only exist at run time, such as a configuration's or a record store's:

```text
OrderResource's slug `Packing_Queue` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is
```

`packing-queue` fixes that one. The boot also refuses two registrations on one slug, as [the resource boot errors](../reference/boot-resources.md#two-resources-share-a-slug) show.

A record's segment is its model's route key, which `#[model(route_key = "..")]` names: products use their slugs and orders their numbers. A key that doesn't parse as the route key's type, or that matches no record that the user reaches, answers `404`. [Typed links](linking.md) add the tenant's and the cluster's prefixes.

Relation groups and URL, client and notification actions take keys of their own from their labels, so **View on blog** gives `view-on-blog`.

## Avoid reserved paths [#avoid-the-panels-own-paths]

A fixed route of the panel wins over a resource's for the methods that it takes. A resource on one of those paths would lose those requests to the panel, so the boot refuses it:

```text
CustomerResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

No resource, page or cluster takes one of these slugs.

| Area | Reserved slugs |
|---|---|
| Account | `logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation` |
| Panel endpoints | `uploads`, `database-notifications`, `queued-runs`, `global-search`, `lang`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready` |
| Integrations | `api`, `mcp`, `oauth`, `access-tokens`, `ai-clients`, `assistant`, `screens` |

The panel takes more as you enable them:

- The account pages take their configured paths, `login`, `register`, `forgot-password` and `reset-password` by default.
- The activity log takes `activity` once the panel shows its page.
- Tenant billing takes its route's slug, `billing` by default.
- A home dashboard takes `actions` and `fields`.

A panel with tenants puts each tenant's slug where a resource's would stand in another panel. [`tenancy::is_reserved_slug`](../../users-and-access/tenant-pages.md#register-a-store) checks a tenant's slug against the table, `new`, `manifest.webmanifest` and the account pages' default paths, ignoring case.

Below a record, `create`, `edit`, `action-modal`, `expansion`, `record-view`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients` are taken, so neither a [record page](record-pages.md) nor a nested resource may use them.

## Join a cluster [#put-the-resource-in-a-cluster]

`cluster = SettingsCluster` puts the resource in the [cluster](../panels/clusters.md), whose path, breadcrumb and sub-navigation it takes. A configured registration takes the cluster's prefix too, or its configuration's own `cluster`. A nested resource lives under its parent record, so the macro refuses a `cluster` or a `configuration` on one.

## See also

- How-to: [Organize the navigation](../panels/navigation.md)
- Reference: [Resource definition](definition.md)
- Reference: [Resource, relationship and tenancy boot errors](../reference/boot-resources.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
