---
title: Resource, relationship and tenancy boot errors
description: Find exact diagnostics, their causes and configuration fixes for this declaration area.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find the message that the boot reported for your declaration, then correct the configuration it names. The examples use Shop's names; your report names your own types, columns and paths. [Types and boot checks](../concepts/type-safety.md) explains when these checks run.

## Slug spelling

```text
MediaFileResource's slug `media/cafés` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is
```

Every slug that a declaration supplies at run time is lowercase ASCII letters and digits joined by single dashes. The resource macro refuses an invalid slug as it compiles, and the boot checks the slugs of pages, dashboards and stores, which it sees only at run time.

## Slugs, paths and labels

### Two resources share a slug

```text
OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
```

Give each resource or page a `slug` of its own, so that every route stays reachable.

### A slug that the panel's own routes take

```text
UploadResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

A fixed segment of the panel's own routes wins over a slug whatever the method, so the resource's pages would answer with the panel's route or a `405`. Choose a slug outside the panel's own paths: signing in and the account (`logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation`), the panel's endpoints (`uploads`, `database-notifications`, `queued-runs`, `global-search`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready`), the integrations (`mcp`, `oauth`, `access-tokens`, `ai-clients`), the login pages' slugs, and the activity log's and billing's pages once the panel turns them on. [Avoid reserved paths](../resources/labels-and-urls.md#avoid-the-panels-own-paths) lists them by area.

### An empty label

```text
ProductResource has an empty label on the column `sku`: give each a label, as in `.label("Title")`
```

Set a label with text, such as `.label("SKU")`, or a key of one of your catalogs.

### A login page's slug

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

Give the page one path segment, such as `sign-in`, rather than a path of several.

### A home dashboard and a home URL

```text
it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Choose one destination for the panel's root: give the dashboard a `SLUG`, or remove the panel's `home_url`.

### A dashboard without a title

```text
SalesDashboard is at `sales` and has no title, which its page and sidebar item show: give it a `TITLE`
```

Define the dashboard's `TITLE`, which its page and its navigation item show.

### A custom page's component

```text
StockReportPage's `COMPONENT` is empty: give it the name that the asset module registers
```

```text
StockReportPage's component `Halogen/StockReport` is in Halogen's own `Halogen/` namespace: give it a name of its own
```

Set `COMPONENT` to the name that your asset module registers, outside Halogen's `Halogen/` namespace.

## Relationships

### A relationship to a model without a resource

```text
the `products` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

Register the related model's resource, whose policy and query scope bound the records that the field offers.

### A relation manager of a model without a resource

```text
the `customers` resource's relation manager of `orders` manages records of a model that the panel has no resource for: add that model's resource, whose query scope and policy the manager's records keep to
```

Register the managed model's resource on this panel before adding its relation manager.

### An action's select has no matching form select

```text
ProductResource's form has no relationship select of the same column and title as the action `change-category`'s `category_id`: an action's relationship select chooses among the records that the form's does
```

Add a relationship select to the resource's form with the same foreign key and the same title column as the action's select.

### A relationship select over a column no relation holds

```text
OrderResource's relationship select of `customer_id` writes a related record's key in a column that no `#[belongs_to]` relation of Order holds its key in: choose the relation's foreign key, as in `Select::relationship(Post::user_id, User::name)`
```

Bind the select to the foreign key of a declared belongs-to relation, such as `Order::customer_id` with `Customer::name`.

## Tenancy

### A resource that doesn't say whose its records are

```text
the `orders` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

Declare the tenant that owns each resource's records, or share them between every tenant with `without_tenant_scope`.

### A tenant-owned resource in a panel without those tenants

```text
the `orders` resource's records belong to a `Store`, and the panel has no tenants: name them with `.tenant::<Store>()`, or remove `tenant` from the resource
```

Give the panel the tenant model, or remove the resource's tenant ownership.

### A field, column or filter over the tenant's column

```text
OrderResource's form field `store_id` writes the column `store_id`, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field
```

Remove the fields, columns and filters over the tenant's key: the request's tenant supplies it.

### Ownership through a parent

```text
OrderItemResource is owned through `product_id`, which isn't a `#[belongs_to]` relation: a record is owned through the one parent record that its foreign key names
```

```text
the `order-items` resource's records are owned through `order`, and the panel has no resource of `Order` whose records a `Store` owns: add one, whose condition the records keep to
```

```text
OrderItemResource checks that `sku` is unique, across every tenant, since its records are owned through `order`: own them by a column of the tenant's key, or check the value with a rule of its own
```

Own the records through a belongs-to parent whose resource a tenant owns. For a unique value under a parent, write a rule of your own, or own the records by a column of the tenant's key.

### Tenants with guest access

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

Remove guest access: a guest belongs to no tenant.

### Tenant settings without tenants

```text
it sets `tenant_menu_items` without tenants: name them with `.tenant::<T>()`
```

Give the panel its tenant model before the tenant menu's or the tenants' routes' settings.

### A slug attribute of another model

```text
its tenant slug attribute `name` is a column of `Product`, not of its tenants' `Store`
```

Pass a column of the tenant model, such as `Store::slug`.

### A tenant menu item without a URL

```text
a tenant menu item has no URL: give it one, as in `MenuItem::new("Style guide").url("/style-guide")`
```

Give the tenant menu's item the URL it leads to.

### Duplicate tenant menu actions

```text
the tenant menu has the action `switch-store` twice
```

Add each action to the tenant menu once.

### A tenant route prefix with several segments

```text
the tenants' route prefix `stores/current` isn't one path segment of letters, digits, `-` and `_`
```

Use a prefix of one segment, such as `stores`.

### An invalid billing slug

```text
the tenants' billing route slug `account/billing` isn't one path segment of letters, digits, `-` and `_`
```

Use a billing slug of one segment, such as `billing`.

### A tenant domain

```text
its tenant domain `shop.example.com` isn't a host with one `{tenant}` label, such as `{tenant}.example.com`
```

```text
its tenants answer on their own hosts, `{tenant}.example.com`, where `tenant_route_prefix` has no path to shape: drop it, and find the tenants by their model's route key, as `#[model(route_key = "slug")]` sets it
```

Give the host one `{tenant}` label, remove the settings of the path's prefix, and find the tenants by their model's route key.

### A subscription that nothing confirms

```text
the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with `.tenant_billing_provider(provider)`
```

Register a billing provider that confirms the subscription.

### A billing provider for another model

```text
its billing provider bills `Customer`, not its tenants' `Store`
```

Implement the provider for the panel's tenant model.

### A billing slug taken by another page

```text
its billing page is at `orders` under a tenant, which a resource or a page takes too: give the one or the other another slug, as with `tenant_billing_route_slug`
```

Choose a billing slug that no resource or page takes.

## Dashboards and record pages

### A widget restricted to a resource page on a dashboard

```text
ShopDashboard's widget `shop-overview` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

Remove `on` from the widgets of a dashboard.

### A unique dashboard filter

```text
ShopDashboard's filters can't have `number`: a `unique` rule needs a table
```

Remove the `unique` rules from the dashboard's filters, which have no model's table to check.

### A record page takes a reserved slug

```text
PackingSlipPage takes the path of one of the record's own routes: give it another slug
```

Choose a slug for the record page outside its resource's own record routes.

### A record page uploads files

```text
PackingSlipPage can't show a file field: a record page takes no uploads, so its record's edit page edits the files
```

Edit the files on the resource's edit page, which owns the upload routes.

### A record page needs a resource-only field

```text
PackingSlipPage can't show `customer_id`: a relationship select needs a resource of its records, which a page hasn't
```

Move the fields that need the resource's routes or the model's uniqueness checks to the resource's form.

### A conditional relation manager used as a page

```text
CustomerResource's relation page `orders` has `is_visible`, which a page of the record's sub-navigation can't follow: show it as a tab of `relation_managers` instead
```

Show a relation manager that is visible on some records as a tab of `relation_managers`, rather than a page of the record's sub-navigation.

### Duplicate sub-navigation pages

```text
OrderResource's sub-navigation lists `edit` twice
```

List each page of the record's sub-navigation once.

## Nested resources

### A nested resource needs live state

```text
OrderItemResource can't show `quantity`: its `after_state_updated` needs the form's state, which a nested resource's form doesn't send
```

Remove the live state's hooks from the nested resource's form, which has no route for them.

### A nested resource needs an options route

```text
OrderItemResource can't show `product_id`: its options need a route of the resource's, which a nested resource hasn't
```

Choose fields whose options load with the page, or register the resource at the top level.

### A nested resource runs form actions

```text
OrderItemResource's form can't run a form action on the server: a nested resource's form doesn't run them
```

Remove the form actions that run on the server from the nested resource.

### A nested resource uploads files

```text
OrderItemResource can't show a file field: a nested resource takes no uploads
```

Edit the files through a top-level resource.

### A nested resource edits cells

```text
OrderItemResource can't edit its records in its table: a nested resource's records are edited on their pages
```

Replace the editable cells with columns that show the values: a nested resource's records are edited on their pages.

### A nested slug shadows a record route

```text
OrderItemResource's slug `create` is one of its parent record's own routes: give it another
```

Choose a slug outside the parent record's own routes, such as `items`.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Set labels, URLs and navigation](../resources/labels-and-urls.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
