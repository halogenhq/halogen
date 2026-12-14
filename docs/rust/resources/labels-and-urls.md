---
title: Set labels, URLs and navigation
description: Set resource labels, route segments, navigation items and badges, record titles and page headings, and register a resource twice.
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

Give a [registered resource](create-a-resource.md) the words your team uses. You can name a group of records, title one record and choose its [route](../reference/routes.md) independently.

## Set the record labels

Present users as **Team** at `/admin/team`. The resource calls one user a team member and uses their name as the title. Its `TeamPolicy` limits management to admins and prevents them from deleting themselves.

::include[../../../rust/examples/shop/src/docs/resources/labels_and_urls.rs#resources/labels-and-urls/1]{meta='title="src/admin/resources/team.rs"'}

Halogen uses model labels in page headings, buttons, palette commands and messages. A literal `model_label` supplies the plural unless you set it. The plural supplies the navigation label unless you set that too.

A [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog) such as `ShopText::TeamMember` resolves per request. Supply the plural explicitly for a translated singular and the navigation label for a translated plural. Missing the plural fails compilation.

```text
a model label from a catalog derives no plural: give `plural_model_label` too
```

| Model | Derived slug | Singular | Navigation |
|---|---|---|---|
| `Customer` | `customers` | customer | Customers |
| `OrderItem` | `order-items` | order item | Order Items |
| `Category` | `categories` | category | Categories |

Words split before capitals following lowercase letters and at acronym boundaries. Digits stay with the preceding word. The last word takes its English plural. `Person` gives `people` and `Media` stays `media`. Both `HTTPLog` and `HttpLog` give `http-logs`. Set explicit labels to keep **HTTP** capitalized.

## Arrange navigation

| Argument | Controls |
|---|---|
| `navigation_icon`, `navigation_active_icon` | Icons at rest and while active |
| `navigation_group` | Labelled group on the panel |
| `navigation_sort` | Lower positions first, ties in registration order |
| `navigation_parent_item` | Resource above this item |
| `navigation = false` | Omit the item while keeping the routes |

Place categories under products in `Department::Catalog`. The folder opens when the item is active.

::include[../../../rust/examples/shop/src/docs/resources/labels_and_urls.rs#resources/labels-and-urls/3]{meta='title="src/admin/resources/categories.rs"'}

The [navigation](../panels/navigation.md) shows the item to users with `view_any`. Hiding it leaves route authorization in force.

## Count work on the item [#show-a-badge-on-the-item]

Count processing orders in `navigation_badge`. Start with `Self::scoped_query(user)?` so the count includes only orders the user can reach. A positive count gets a warning badge. Zero returns `None`.

::include[../../../rust/examples/shop/src/docs/resources/labels_and_urls.rs#resources/labels-and-urls/4]{meta='title="src/admin/resources/orders.rs"'}

Badges load after the page. A cluster displays them in its sub-navigation. A [nested badge](nested-resources.md#count-records-on-the-parents-sub-navigation) takes the parent too and appears under that record.

## Name individual records

`record_title_attribute` chooses the title column and the column pickers search. Without it, the route key supplies the title. Keep the order number searchable while adding the customer's name to the displayed title with `record_title`.

::include[../../../rust/examples/shop/src/docs/resources/labels_and_urls.rs#resources/labels-and-urls/5]{meta='title="src/admin/resources/orders.rs"'}

The synchronous title function reads the customer loaded by `query`. When a save returns an order without loaded relations, `try_loaded()` gives `None` and the toast uses the number alone.

Record titles also appear in headings, browser tabs, breadcrumbs, confirmations and bulk results. Relation managers use the related resource's title. Declaring `record_title` on a manager fails compilation.

## Word the page headings

By default, catalog messages such as `resources.pages.create.title` combine the resource labels and record title. Use `page_heading` to add a shipping reminder on List and a different message on Edit for shipped orders.

::include[../../../rust/examples/shop/src/docs/resources/labels_and_urls.rs#resources/labels-and-urls/6]{meta='title="src/admin/resources/orders.rs"'}

| Field of `PageHeading` | Effect |
|---|---|
| `title` | Sets the browser title and supplies the heading unless overridden |
| `heading` | Sets the visible page heading |
| `subheading` | Adds a line below the heading |
| `breadcrumb` | Changes the [last breadcrumb](../panels/breadcrumbs.md) |

Leave a field `None` for its default. The hook takes a `ResourcePage`, the same type that [typed links](linking.md) name: `Index`, `Create`, `Edit(&record)` or `View(&record)`. It runs on each visit, takes the user and can be async. A manager has no page of its own and can't declare it.

## Register a resource twice [#register-a-configured-resource]

Give the same orders table two routes. `OrderList::All` is the default. `OrderList::Packing` lists processing orders at `packing-queue` and omits creation. Implement `ResourceConfiguration` for the enum and name it in the resource attribute.

::include[../../../rust/examples/shop/src/docs/resources/labels_and_urls.rs#resources/labels-and-urls/7]{meta='title="src/admin/resources/orders.rs"'}

| Configuration method | Default |
|---|---|
| `slug` | Resource's URL segment |
| `model_label`, `plural_model_label` | Resource's singular and plural |
| `navigation_label` | Resource's navigation label |
| `has_create_page` | `true`. With `false`, List omits creation and Create and Store return `404`. |

Both `query` and `page_heading` can take the configuration third. Bring `OrderList` and `OrderResource` into scope in the panel module. Register the default with `resource` and the packing queue with `configured_resource`.

::include[../../../rust/examples/shop/src/docs/resources/labels_and_urls.rs#resources/labels-and-urls/8]{meta='title="src/admin/mod.rs"'}

`packing_queue` uses `configured_url` for that registration's list. Use `configured_url_in::<P>` for another panel. Ordinary `url` and `scoped_query` use the default configuration.

Each registration has its own routes and navigation item. Saves stay within that registration. All share the form, table and infolist. Type-based navigation and relationship links use the first registration. Global search uses it too, so each record appears once.

## Choose valid route segments

Use lowercase ASCII letters and digits separated by single dashes. The macro checks derived and explicit slugs. Give a non-ASCII name an explicit slug. Boot checks configured slugs and rejects duplicate paths.

The model key supplies the record segment. Products use slugs and orders use numbers. A key that can't be parsed returns `404`. Use [typed links](linking.md) to include tenant and cluster prefixes.

Relation groups and URL, client and notification actions derive separate keys from their labels. For example, **View on blog** gives `view-on-blog`.

## Avoid reserved paths [#avoid-the-panels-own-paths]

Fixed routes take precedence even for methods they don't accept. To prevent a request reaching the wrong route or returning `405`, the panel rejects collisions at boot.

```text
CustomerResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

| Area | Reserved first segments |
|---|---|
| Account | `logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation` |
| Panel endpoints | `uploads`, `database-notifications`, `queued-runs`, `global-search`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready` |
| Integrations | `api`, `mcp`, `oauth`, `access-tokens`, `ai-clients` |

Account pages use their configured paths, by default `login`, `register`, `forgot-password` and `reset-password`. Activity and billing reserve their paths when enabled. A home dashboard uses `actions` and `fields`. Check tenant slugs with [`tenancy::is_reserved_slug`](../tenancy/tenant-pages.md), which also reserves `new` and `manifest.webmanifest`.

Under a record, avoid `edit`, `columns`, `fields`, `actions`, `relations`, `discussion`, `access-tokens` and `ai-clients`. Nested resources also exclude `create`.

Boot checks names supplied at runtime, including store slugs the macro can't resolve.

```text
ReportsPage's slug `Http_Logs` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is
```

Use `http-logs` for that path.

## Join a cluster [#put-the-resource-in-a-cluster]

Set `cluster = SettingsCluster` to inherit the [cluster's](../panels/clusters.md) path, breadcrumb and navigation. Configured registrations use the prefix too. A nested resource belongs under its parent and accepts neither a cluster nor a configuration.

## See also

- Reference: [Resource definition](definition.md)
- Reference: [Resource, relationship and tenancy boot errors](../reference/boot-resources.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
