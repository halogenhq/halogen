---
title: Set labels, URLs and navigation
description: Set a resource's labels, slug, sidebar item and badge, record titles and page headings, and register one resource twice with Clone.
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

Shop lists its users as **Team** at `/admin/team`. Each user is a team member, titled by their name, and the policy lets admins manage the team but never remove themselves.

::include[../../../go/examples/shop/docs/resources/labels-and-urls/admin/team.go#resources/labels-and-urls/1]{meta='title="admin/team.go"'}

The model labels word the page headings, buttons, palette commands and messages. `ModelLabel` names one record, `PluralModelLabel` several and `NavigationLabel` the sidebar's item. Each label that you leave out comes from the model's type name, whatever the others say: `ModelLabel("team member")` alone keeps the plural **users** and the item **Users**, so the team sets all three.

Each setter takes words or a [catalog's label](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in each request's locale. A catalog's singular needs its plural, and a catalog's plural needs its navigation label, or the panel refuses to boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's team resource: its model label from a catalog derives no plural: give PluralModelLabel too
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's team resource: its plural model label from a catalog derives no navigation label: give NavigationLabel too
```

Without labels, the model's type name gives all of them.

| Model | Derived slug | Singular | Navigation |
|---|---|---|---|
| `Customer` | `customers` | customer | Customers |
| `OrderItem` | `order-items` | order item | Order Items |
| `Category` | `categories` | category | Categories |

The name splits into words before a capital that follows a lowercase letter or a digit, and before the last capital of an acronym that a lowercase letter follows. A digit stays with the word before it. The last word takes its English plural, so `Person` gives `people` and `Media` stays `media`. `HTTPLog` and `HttpLog` both give `http-logs`, so set the labels yourself to keep **HTTP** in capitals.

## Arrange navigation

The resource's setters place its item in the sidebar.

| Setter | Controls |
|---|---|
| `NavigationIcon`, `NavigationActiveIcon` | The icon at rest, and while one of the resource's pages is open |
| `NavigationGroup` | The group of the panel that the item sits in, matched by its label's key with the panel's `NavigationGroups` |
| `NavigationSort` | Its position: items with a sort come first, lowest first, and the rest keep [the panel's order](../panels/navigation.md#declare-navigation-groups) |
| `NavigationParentItem` | The resource that it sits under, in the same group |
| `WithoutNavigation` | No item, with the routes kept |

Shop puts categories under products in the Catalog group. `NavigationParentItem` takes the products' resource value, the one that the panel registers, as in `Resources(products, Categories(products))`. The parent opens while its child's page is open.

::include[../../../go/examples/shop/docs/resources/labels-and-urls/admin/categories.go#resources/labels-and-urls/3]{meta='title="admin/categories.go"'}

The [navigation](../panels/navigation.md) shows the item to a user whose policy allows `ViewAny`. Hiding the item leaves its routes in place, and the policy still authorizes them.

## Count work on the item [#show-a-badge-on-the-item]

The orders item counts the processing orders in `NavigationBadgeFunc`, which takes the request's context and the user. It starts from the resource's `ScopedQuery(ctx)`, so the count takes in only the orders that the user on `ctx` reaches. A count above zero shows as a warning badge, and `nil` shows none.

::include[../../../go/examples/shop/docs/resources/labels-and-urls/badge/orders.go#resources/labels-and-urls/4]{meta='title="admin/orders.go"'}

Badges load after the page does. In a cluster, they show in its sub-navigation. A [nested resource](nested-resources.md#count-records-on-the-parents-sub-navigation) counts in its parent record's sub-navigation with `ParentNavigationBadgeFunc`, which takes that record, and the boot refuses `NavigationBadgeFunc` on a nested resource.

## Name individual records

`RecordTitleAttribute` names the column that titles a record, which the list and the record pages send with each record. Without it, the route key titles the record. Here an order keeps its number as its title attribute, while `RecordTitleFunc` adds the customer's name to the title that it shows.

::include[../../../go/examples/shop/docs/resources/labels-and-urls/title/orders.go#resources/labels-and-urls/5]{meta='title="admin/orders.go"'}

`RecordTitleFunc` takes the request's context and the record, and runs no query: it reads the customer that `QueryFunc` loads with `With("customer")`. The context gives the request's locale, through `i18n.Locale(ctx)`, for a title that needs it. A record can reach the function without its customer, so check the relation before you read it, and title such an order by its number.

A record's title shows in the headings of its edit and View pages, browser tabs, breadcrumbs, confirmations, toasts and global search results. A relation manager has no `RecordTitleFunc`: its own `RecordTitleAttribute` names the column that its attach and associate pickers search.

## Word the page headings

Each page's heading comes from a catalog message, such as `resources.pages.create.title`, over the resource's labels and the record's title. Two setters word it yourself: here the list says when orders ship, and a shipped order's edit page says that it has left.

::include[../../../go/examples/shop/docs/resources/labels-and-urls/heading/orders.go#resources/labels-and-urls/6]{meta='title="admin/orders.go"'}

Each function returns a `schema.PageHeading`, and each field that it sets replaces one part of the page.

| Field of `schema.PageHeading` | Effect |
|---|---|
| `Title` | The browser title, and the heading unless `Heading` is set |
| `Heading` | The visible heading |
| `Subheading` | A line below the heading |
| `Breadcrumb` | The [last breadcrumb](../panels/breadcrumbs.md) |

A field left `nil` keeps its default, and the zero `PageHeading` keeps them all. `PageHeadingFunc` words the list and the create page, which load no record, and takes the page as a `halogen.RecordLessPage`: `RecordLessPageIndex` or `RecordLessPageCreate`. `RecordHeadingFunc` words the edit and View pages, and takes the page's operation, `schema.OperationEdit` or `schema.OperationView`, with the record. A resource may set both. Each takes the request's context first and the user, and runs on every visit. A relation manager has no page of its own, and neither setter.

## Register a resource twice [#register-a-configured-resource]

One orders table serves two routes. `Orders` lists every order, and `PackingQueue` lists the processing orders at `packing-queue`, with no create page. `Clone` returns a copy of the resource, and the setters after it change the copy alone.

::include[../../../go/examples/shop/docs/resources/labels-and-urls/queue/orders.go#resources/labels-and-urls/7]{meta='title="admin/orders.go"'}

The copy starts with everything that the resource set before `Clone`, and each setter after it replaces one part for its registration.

| Setter on the copy | Sets |
|---|---|
| `Slug` | Its URL segment, which no other registration may share |
| `ModelLabel`, `PluralModelLabel` | Its singular and plural |
| `NavigationLabel` | Its navigation label |
| `NavigationGroup`, `NavigationIcon`, `NavigationSort` | Its group, icon and position |
| `Cluster` | Its cluster, whose path and sub-navigation it joins |
| `QueryFunc` | Its query, in place of the resource's |
| `WithoutCreatePage` | No creation: the list offers none, and Create and Store answer `404` |

The panel registers both values. Pass the copy the resource that the panel lists.

::include[../../../go/examples/shop/docs/resources/labels-and-urls/queue/panel.go#resources/labels-and-urls/8]{meta='title="admin/panel.go"'}

`PackingQueueURL` links to that registration's list with its `IndexURL`, and `IndexURLIn` does the same in another panel. `CreateURL`, `EditURL` and `ViewURL` of each value lead to that registration's pages.

Each registration has its own routes and navigation item, and a save stays in the registration that it came from. The form, table and infolist are copied, and a setter after `Clone` replaces them for the copy alone. Global search shows each record once, under the registration that comes first.

## Choose valid route segments

A slug is lowercase ASCII letters and digits, joined by single dashes. `Slug` takes any string, so the boot checks every slug, derived or set, and a model named in another script needs one set by hand:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's Team_Members resource: its slug "Team_Members" isn't in kebab case: set one with Slug, such as "team-members"
```

`Slug("team-members")` fixes that one. The boot also refuses two registrations on one slug, as [the resource boot errors](../reference/boot-resources.md#two-resources-share-a-slug) show.

A record's segment is its model's route key, which a `RouteKeyName` method names: products use their slugs and orders their numbers. A key that matches no record that the user reaches answers `404`. [Typed links](linking.md) add the tenant's and the cluster's prefixes.

Relation groups and URL, client and notification actions take keys of their own from their labels, so **View on blog** gives `view-on-blog`.

## Avoid reserved paths [#avoid-the-panels-own-paths]

A fixed route of the panel wins over a resource's for the methods that it takes. A resource on one of those paths would lose those requests to the panel, so the boot refuses it, as for `Slug("uploads")`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's uploads resource has the slug uploads, one of the panel's own paths, whose routes would answer in its place: give it another
```

No resource, schema page or custom page takes one of these as its first segment, in any letter case.

| Area | Reserved first segments |
|---|---|
| Account | `logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation` |
| Panel endpoints | `uploads`, `database-notifications`, `queued-runs`, `global-search`, `lang`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready` |
| Integrations | `api`, `mcp`, `oauth`, `access-tokens`, `ai-clients`, `assistant`, `screens` |

The panel takes more as you enable them:

- The account pages take their configured paths, `login`, `register`, `forgot-password` and `reset-password` by default.
- The activity log takes `activity` once the panel shows its page.
- Tenant billing takes its route's slug, `billing` by default.
- A home dashboard takes `actions` and `fields`.

A panel with tenants puts each tenant's slug where a resource's would stand in another panel. [`tenancy.IsReservedSlug`](../../users-and-access/tenant-pages.md#register-a-store) checks a tenant's slug against the table, `new`, `manifest.webmanifest` and the account pages' default paths, in any letter case.

Below a record, `create`, `edit`, `action-modal`, `expansion`, `record-view`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients` are taken, so neither a [record page](record-pages.md) nor a nested resource may use them.

## Join a cluster [#put-the-resource-in-a-cluster]

`Cluster` puts the resource in the [cluster](../panels/clusters.md), whose path, breadcrumb and sub-navigation it takes. A copy from `Clone` takes the cluster's prefix too, unless it sets its own `Cluster`. A nested resource lives under its parent record, so the boot refuses one that joins a cluster: let its parent join instead.

## See also

- How-to: [Organize the navigation](../panels/navigation.md)
- Reference: [Route registration and typed URLs](../reference/routes.md)
- Reference: [Resource, relationship and tenancy boot errors](../reference/boot-resources.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
