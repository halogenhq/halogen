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

A [registered resource](create-a-resource.md) speaks in the words your team uses. The name of its records, the title of one record and its [route](../reference/routes.md) are each set on their own.

## Set the record labels

Shop lists its users as **Team** at `/admin/team`. One user is a team member, titled by their name, and `TeamPolicy` lets admins manage the team but never delete themselves.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/1]{meta='title="src/admin/resources/team.rs"'}

The model labels word page headings, buttons, palette commands and messages. A literal `model_label` gives the plural unless you set `plural_model_label`, and the plural gives the navigation label unless you set that as well.

A [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog) such as `ShopText::TeamMember` is translated on each request, so nothing can be derived from it. A translated singular needs its plural, and a translated plural needs its navigation label. Leaving out the plural fails to compile:

```text
a model label from a catalog derives no plural: give `plural_model_label` too
```

Without labels, the model's name gives all of them.

| Model | Derived slug | Singular | Navigation |
|---|---|---|---|
| `Customer` | `customers` | customer | Customers |
| `OrderItem` | `order-items` | order item | Order Items |
| `Category` | `categories` | category | Categories |

The name splits into words before a capital that follows a lowercase letter, and at the end of an acronym. A digit stays with the word before it. The last word takes its English plural, so `Person` gives `people` and `Media` stays `media`. `HTTPLog` and `HttpLog` both give `http-logs`; set the labels yourself to keep **HTTP** in capitals.

## Arrange navigation

The resource's arguments place its item in the sidebar.

| Argument | Controls |
|---|---|
| `navigation_icon`, `navigation_active_icon` | The icon at rest and while active |
| `navigation_group` | The labelled group of the panel it sits in |
| `navigation_sort` | Its position: lower comes first, and a tie keeps registration order |
| `navigation_parent_item` | The resource it sits under |
| `navigation = false` | No item, with the routes kept |

Shop puts categories under products in `Department::Catalog`. The parent opens while its child's page is active.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/3]{meta='title="src/admin/resources/categories.rs"'}

The [navigation](../panels/navigation.md) shows the item to a user whose policy allows `view_any`. Hiding the item doesn't touch its routes, which the policy still authorizes.

## Count work on the item [#show-a-badge-on-the-item]

The orders item counts the processing orders in the `async` hook `navigation_badge`. It starts from `Self::scoped_query(user)?`, so the count takes in only the orders that user can reach. A count above zero shows as a warning badge, and zero returns `None`, which shows none. A resource that isn't nested receives its parent as `&()`.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/4]{meta='title="src/admin/resources/orders.rs"'}

Badges load after the page does. In a cluster, they show in its sub-navigation. A [nested resource's badge](nested-resources.md#count-records-on-the-parents-sub-navigation) takes its parent record and shows under it.

## Name individual records

`record_title_attribute` names the column that titles a record and that the column pickers search. Without it, the route key titles the record. An order stays searchable by its number while `record_title` adds the customer's name to the title it shows.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/5]{meta='title="src/admin/resources/orders.rs"'}

The `record_title` hook isn't `async`: it reads the customer that `query` loads. A save can hand back an order whose relations aren't loaded: `try_loaded()` then gives `None`, and the toast names the order by its number.

A record's title also shows in headings, browser tabs, breadcrumbs, confirmations and bulk results. A relation manager titles its records with the related resource's title, and `RelationManagerHooks` has no `record_title`.

## Word the page headings

Each page's heading comes from a catalog message, such as `resources.pages.create.title`, over the resource's labels and the record's title. `record_heading` words it yourself: here the list reminds the team when orders ship, and a shipped order's edit page says that it has left.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/6]{meta='title="src/admin/resources/orders.rs"'}

The hook returns a `PageHeading`, and each field it sets replaces one part of the page.

| Field of `PageHeading` | Effect |
|---|---|
| `title` | The browser title, and the heading unless `heading` is set |
| `heading` | The visible heading |
| `subheading` | A line below the heading |
| `breadcrumb` | The [last breadcrumb](../panels/breadcrumbs.md) |

A field left `None` keeps its default. `record_heading` takes the page as a `ResourcePage`, the type that [typed links](linking.md) name: `Index`, `Create`, `Edit(&record)` or `View(&record)`, so the edit and View pages read the record for it. `page_heading` takes a `RecordLessPage` instead and words the list and the create page alone, which read no record. A resource writes one of the two. Both are `async`, run on every visit and take the user and the registration's configuration, `&()` without one. A relation manager has no page of its own, and `RelationManagerHooks` has neither hook.

## Register a resource twice [#register-a-configured-resource]

One orders table serves two routes. `OrderList::All` is the default, and `OrderList::Packing` lists the processing orders at `packing-queue`, with no create page. The enum implements `ResourceConfiguration`, and the resource attribute names it.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/7]{meta='title="src/admin/resources/orders.rs"'}

Each method of the configuration overrides one part of the resource for its registration.

| Configuration method | Default |
|---|---|
| `slug` | The resource's URL segment |
| `model_label`, `plural_model_label` | The resource's singular and plural |
| `navigation_label` | The resource's navigation label |
| `has_create_page` | `true`. With `false`, the list offers no creation, and Create and Store answer `404`. |

`configuration = OrderList` makes `OrderList` the `Configuration` of the resource's `ResourceHooks`, which `query`, `page_heading` and `record_heading` take as their third argument. The panel's module brings `OrderList` and `OrderResource` into scope, registers the default with `resource` and the packing queue with `configured_resource`.

::include[../../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/8]{meta='title="src/admin/mod.rs"'}

`packing_queue` links to that registration's list with `configured_url`, and `configured_url_in::<P>` does the same in another panel. `url` and `scoped_query` use the default configuration.

Each registration has routes and a navigation item of its own, and a save stays in the registration it came from. The form, table and infolist are shared. Navigation by type and relationship links go to the first registration, and so does global search, which shows each record once.

## Choose valid route segments

A slug is lowercase ASCII letters and digits, joined by single dashes. The macro checks both derived and explicit slugs, so a name in another script needs an explicit one. The boot check covers configured slugs and refuses two registrations on one path.

A record's segment is its model's route key: products use their slugs and orders their numbers. A key that doesn't parse answers `404`. [Typed links](linking.md) add the tenant's and the cluster's prefixes.

Relation groups and URL, client and notification actions take keys of their own from their labels, so **View on blog** gives `view-on-blog`.

## Avoid reserved paths [#avoid-the-panels-own-paths]

A fixed route of the panel wins over a resource's for the methods that it takes. A resource on one of their paths would lose those requests to the panel, so the boot check refuses it:

```text
CustomerResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

These first segments are taken.

| Area | Reserved first segments |
|---|---|
| Account | `logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation` |
| Panel endpoints | `uploads`, `database-notifications`, `queued-runs`, `global-search`, `lang`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready` |
| Integrations | `api`, `mcp`, `oauth`, `access-tokens`, `ai-clients`, `assistant`, `screens` |

The account pages take their configured paths, `login`, `register`, `forgot-password` and `reset-password` by default. The activity log and billing take theirs once enabled, and a home dashboard takes `actions` and `fields`. [`tenancy::is_reserved_slug`](../tenancy/tenant-pages.md) checks a tenant's slug against these, and against `new` and `manifest.webmanifest` too.

Below a record, `edit`, `columns`, `fields`, `actions`, `relations`, `discussion`, `access-tokens` and `ai-clients` are taken, and a nested resource can't use `create` either.

The boot check also covers names that only exist at run time, such as a store's slug, which the macro can't see:

```text
ReportsPage's slug `Http_Logs` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is
```

`http-logs` fixes that one.

## Join a cluster [#put-the-resource-in-a-cluster]

`cluster = SettingsCluster` puts the resource in the [cluster](../panels/clusters.md), whose path, breadcrumb and navigation it takes. Configured registrations take the cluster's prefix too. A nested resource lives under its parent, so it takes neither a cluster nor a configuration.

## See also

- Reference: [Resource definition](definition.md)
- Reference: [Resource, relationship and tenancy boot errors](../reference/boot-resources.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
