---
title: Resource, relationship and tenancy boot errors
description: Find exact diagnostics, their causes and configuration fixes for resources, pages, relations, record pages, nesting and tenants.
type: reference
related:
  - reference/boot-errors
  - getting-started/how-it-works
  - resources/record-pages
  - users-and-access/tenancy
prerequisites:
  - getting-started/how-it-works
---

Find the message that the boot reported for your declaration, then correct the configuration it names. The examples use Shop's names, and your report names your own types, columns and paths. [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety) explains when these checks run, and [Diagnose a failed boot](boot-errors.md) shows the whole report.

A resource or a page is named by its type, as `ProductResource` or `SettingsPage`, and a record page by its resource and its slug, as ``ProductResource's record page `shelf` ``. A message that starts with `the` names the resource or the page by its slug.

## Slug spelling

```text
MediaFileResource's slug `media/cafés` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is
```

Every slug is lowercase ASCII letters and digits joined by single dashes. The resource macro refuses a declared slug as it compiles ([Compiler diagnostics](compile-errors.md#slug-spelling)), and the boot checks the slugs that only the running panel knows: the `SLUG` of a custom page's or a dashboard's `PanelPage`, a page's slug in `page_with` and a record store's slug.

## Slugs, paths and labels

### Two resources share a slug

```text
OrderResource and CustomerResource share the slug `orders`, so only the first would be reachable: give each its own
```

Give each resource, page and dashboard a `slug` of its own, so that every route stays reachable.

### A slug that the panel's own routes take

```text
UploadResource's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it another
```

A fixed segment of the panel's own routes wins over a slug for the methods that the route takes, so the resource would lose those requests to the panel. Choose a slug outside the panel's own paths:

- Signing in and the account: `logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation`, and the slugs of the login, password reset and registration pages.
- The panel's endpoints: `uploads`, `database-notifications`, `queued-runs`, `global-search`, `lang`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready`, and `activity` once the panel opens the Activity page.
- The integrations: `api`, `mcp`, `oauth`, `access-tokens`, `ai-clients`, `assistant`, `screens`.

See [Choose a path](../../resources/labels-and-urls.md#choose-a-path) for the slug rules.

### An empty label

```text
ProductResource has an empty label on the column `sku`: give each a label, as in `.label("Title")`
```

Set a label with words, such as `.label("SKU")`, or a key of one of your catalogs. The message lists every empty label of the declaration: its navigation label, form fields, columns, filters and actions.

### A login page's slug

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

Give the page one path segment, such as `sign-in`, rather than a path of several.

### A home dashboard and a home URL

```text
it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Choose one destination for the panel's root: give the dashboard's `PanelPage` a `SLUG`, or remove the panel's `home_url`.

### A dashboard without a title

```text
ReportsDashboard is at `reports` and has no title, which its page and sidebar item show: give it a `title`
```

Return a nonempty `title` from the dashboard's `PanelPage`, which its page and its sidebar item show. The home dashboard's heading falls back to the panel's translated **Dashboard**.

### A custom page without a title

```text
StockReportPage has an empty title: give it a `title`
```

Return a nonempty label from the `title` of the custom page's `PanelPage`.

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

Register the related model's resource on this panel. Its policy and query scope bound the records that the field offers, and its form saves the records that an option form creates.

### A page's relationship to a model without a resource

```text
the `settings` page's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

```text
the `low-stock` page's table lists the records of a model that the panel has no resource for: add that model's resource, whose table and policy the page's table follows
```

```text
the `products` resource's record page `shelf`'s `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

A schema page's or a record page's relationship select, and a schema page's table of model records, read through the related model's resource. Register that resource on the panel. A page's table over a `TableSource` reads its own rows and needs no resource; [Tables backed by a source](boot-tables.md#tables-backed-by-a-source) lists its checks.

### A relation manager of a model without a resource

```text
the `customers` resource's relation manager of `orders` manages records of a model that the panel has no resource for: add that model's resource, whose query scope and policy the manager's records keep to
```

Register the managed model's resource on this panel before you add its relation manager.

### An option form the related resource can't save

```text
the `products` resource's `category_id` creates a record through a form that the `categories` resource can't save: the resource's own form has no field `description`, which it could save
```

A create option form, from `create_option_form_with`, saves through the related resource's create. Give that form only fields of the related resource's own form, and every field that a create of its model needs. The message names each field it lacks or can't save.

### A layout that can't edit its related record

```text
OrderResource's form edits the `customer` relation's record and writes its foreign key `customer_id` too, which would relate another record: keep the layout or the field
```

A [layout over a related record](../../forms/sections.md#edit-one-related-record) is the one field of its form that relates the record. Remove the select or the hidden field of the foreign key, or choose an existing record with that select and drop the layout. Two layouts over one relation fail too:

```text
OrderResource's form edits the `customer` relation's record in two layouts: put its fields in one
```

```text
CouponResource's form edits the `customer` relation's record, but the one modal of a simple resource can't follow each record's policy: give the resource its own create and edit pages, or edit the record in its own resource
```

Drop `simple` from the resource, or edit the customers in theirs. The items of a repeater and the fields of another related record hold no such layout either.

### An action's select of a model without a resource

```text
the `products` resource's action `change-category` relates its `category_id` to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

Register the related model's resource on this panel. The message starts with what holds the action: a resource, a relation manager, a page, the panel, the user menu, the tenant menu or a multi-factor provider.

### A relationship select over a column no relation holds

```text
OrderResource's relationship select of `customer_id` writes a related record's key in a column that no `#[belongs_to]` relation of Order holds its key in: choose the relation's foreign key, as in `Select::relationship(Post::user_id, User::name)`
```

Bind the select to the foreign key of a declared belongs-to relation, such as `Order::customer_id` with `Customer::name`.

## Pages, record pages and dashboards

A schema page's and a record page's form is an input struct rather than a model's row, so it has no table of its own, and its options come through the related resources' routes. The input of an action's modal has no table either. [Build a page from fields, tables and widgets](../../panels/pages.md#choose-related-records-and-check-unique-values) and [Add pages under a record](../../resources/record-pages.md#choose-related-records-check-unique-values-and-upload-files) show the fields that a page takes.

### A unique rule without its column

```text
SettingsPage can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
```

```text
ProductResource's record page `shelf` can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
```

```text
the action `receive-stock` can't check that `sku` is unique: an action's input has no table, so name the column to check with `unique_in`
```

Replace `unique()` with `unique_in(Product::sku)`, which names the table and the column that the rule checks. On a record page, the rule ignores the page's record when it is a record of that column's model.

### A page's version beside a field named version

```text
SettingsPage has a `version`, which its form sends under the name of its field `version`: rename the field
```

A schema page with a `version`, its own or its store's, sends it under the name `version`, where a field of that name would overwrite it. Bind the field to another name, such as `release`. The attribute refuses a `version` on a page without a `submit`, which would check no save:

```text
a page's `version` checks its saves, and it has no `submit` to save: add `submit`, or remove `version`
```

### A relationship whose model is unknown

```text
SettingsPage can't show `tags`: its related model is unknown, so no resource can serve its options
```

Choose the related records with a field that names the related model's column, such as `Select::relationship(Settings::category_id, Category::name)`, whose resource serves the options.

### An option form outside a resource's form

```text
ProductResource's record page `shelf` can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
```

```text
ProductResource's record page `shelf` can't show `category_id`: a page serves no table to choose from: drop `table_select`, and let the select search its options
```

```text
ProductsRelationManager's form opens no option form: drop `create_option_form` and `edit_option_form` from its `category_id` select, which the resource's form can have
```

Remove `create_option_form`, `create_option_form_with` and `edit_option_form` from the select, which still searches its options as the user types. A resource's form alone opens an option form. The related resource's table, from `table_select`, opens in a relation manager's form too. The boot refuses both in a page's form, among a dashboard's filters, in an action's modal and in the items of a repeater or a builder. Create and edit the related records on their resource's pages.

### A record page takes a reserved slug

```text
ProductResource's record page `actions` takes the path of one of the record's own routes: give it another slug
```

A record's own routes take `create`, `edit`, `action-modal`, `expansion`, `record-view`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients` under its key. Give the page another slug, such as `stock`.

### A record page's form that sends no state

A record page's form runs no `after_state_updated`, no step's `after_validation` and no server form action, since the page sends no form state. The boot names such a field or action with ``ProductResource's record page `shelf`'s form``, as [Live fields outside a form that sends its state](boot-forms.md#live-fields-outside-a-form-that-sends-its-state) and [Form actions outside a form that runs them](boot-actions.md#form-actions-outside-a-form-that-runs-them) show. Move them to the resource's edit form.

### A widget in a page's header and footer

```text
SettingsPage shows the widget `shop-overview` in both its header and its footer, whose data would share one prop
```

Show each widget of a schema page once, in its header or its footer.

### A widget placed on a resource's page

```text
ShopDashboard's widget `shop-overview` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

```text
SettingsPage's widget `shop-overview` is placed on a resource's page with `on`, but a page shows each of its widgets: leave `on` to a resource's header and footer widgets
```

```text
its widget `shop-overview` is placed on a resource's page with `on`, but the home dashboard shows each of the panel's widgets: drop the `on`
```

`on` chooses which of a resource's List, Edit and View pages show a header or footer widget, as [Add widgets to resource pages](../../widgets/dashboards.md#resource-widgets) shows. Remove it from the widgets of a dashboard, a schema page and the panel.

### A dashboard's widgets and the panel's

```text
ShopDashboard's widget `ShopOverview` and the panel's `StockOverview` share the name `shop-overview`, whose data one prop of the dashboard would hold: declare another for one of them with `#[widget(name = "..")]`
```

```text
ShopDashboard leaves out the widget `revenue-per-week`, which the panel doesn't add: drop the `without`
```

```text
ReportsDashboard leaves out the panel's widget `shop-overview` with `without`, but only the home dashboard shows the panel's widgets: drop the `without`
```

The home dashboard shows its own widgets, then the panel's. Give two widgets distinct names, and leave out with `without` only a widget that the panel adds, on the home dashboard.

### A dashboard filter that needs a resource

```text
ShopDashboard's filters can't have `number`: a `unique` rule needs a table
```

```text
ShopDashboard's filters can't have `tags`: its related model is unknown, so no resource can serve its options
```

Remove the `unique` rules from the dashboard's filters, which have no table to check, and choose related records with a select that names the related model's column.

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

## Navigation

The panel's navigation items, clusters and parents are checked at boot, and their messages are in [Navigation and clusters](boot-configuration.md#navigation-and-clusters). A resource's or a schema page's own `navigation_parent_item` and `navigation_active_icon` are checked as the macro compiles, since they shape an item of the panel's navigation:

```text
`navigation_parent_item` shapes an item of the panel's navigation, but a member of `CatalogCluster` shows in the cluster's sub-navigation, which neither nests nor changes its icons: remove it
```

```text
`navigation_active_icon` shapes a navigation item, which `navigation = false` leaves out: remove it
```

```text
`navigation_parent_item` shapes a navigation item, which a nested resource has none of: remove it
```

Remove the argument, or take the declaration out of its cluster. A nested resource shows in its parent record's sub-navigation, and a resource with `navigation = false` shows in no navigation, so neither has an item to shape.

## Tenancy

### A resource that doesn't say whose its records are

```text
the `orders` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

Declare the tenant that owns each resource's records, or share them between every tenant with `without_tenant_scope`. [Assign tenant ownership to records](../../users-and-access/tenancy.md#ownership) compares the declarations.

### A tenant-owned resource in a panel without those tenants

```text
the `orders` resource's records belong to a `Store`, and the panel has no tenants: name them with `.tenant::<Store>()`, or remove `tenant` from the resource
```

```text
the `orders` resource's records belong to a `Store`, and the panel's tenants are `Team`
```

Give the panel the resource's tenant model, or register the resource on a panel whose tenants own its records.

### A field, column or filter over the tenant's column

```text
OrderResource's form field `store_id` writes the column `store_id`, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field
```

```text
OrderResource's column `store_id` searches the column `store_id`, which holds the record's tenant: the list already keeps to the request's tenant, so drop the column's search
```

```text
OrderResource's filter `store` filters by the column `store_id`, which holds the record's tenant: the list already keeps to the request's tenant, so remove the filter
```

Remove the fields, the editing and searching of columns, and the filters over the tenant's key or the join table that owns the records: the request's tenant supplies them.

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

Own the records through a belongs-to parent whose resource a tenant owns. For a unique value under a parent, name its column with `unique_in`, write a rule of your own, or own the records by a column of the tenant's key.

### Tenants with guest access

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

Remove guest access: a guest belongs to no tenant.

### Tenant settings without tenants

```text
it sets `tenant_menu_items` without tenants: name them with `.tenant::<T>()`
```

Give the panel its tenant model before the settings of the tenant menu, the tenants' routes, registration, profile, domain or billing, which the message lists.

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

Give the host one `{tenant}` label, remove the settings of the path's prefix, and find the tenants by their model's route key. [Serve tenants on their own domains](../../users-and-access/tenant-pages.md#domains) sets one up.

### A subscription that nothing confirms

```text
the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with `.tenant_billing_provider(provider)`
```

Register a billing provider that confirms the subscription, as [Require a tenant subscription](../../users-and-access/tenant-pages.md#billing) shows. The message also names each resource and page that requires one.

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

## Nested resources

### A nested slug shadows a record route

```text
OrderItemResource's slug `create` is one of its parent record's own routes: give it another
```

Choose a slug outside the parent record's own routes, such as `items`: `create`, `edit`, `action-modal`, `expansion`, `record-view`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients`.

### A nested resource under a nested resource

```text
ItemReviewResource nests under OrderItemResource, which is nested itself: nest it under a resource of its own
```

The panel binds a nested resource's parent from a resource of its own, so a nested resource nests one level deep. Nest the resource under a resource that has its own pages, or show its records in a relation manager of the nested resource. [Nest a resource under its parent](../../resources/relation-managers.md) shows the declaration.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Add pages under a record](../../resources/record-pages.md)
- How-to: [Assign tenant ownership to records](../../users-and-access/tenancy.md#ownership)
- How-to: [Add widgets to resource pages](../../widgets/dashboards.md#resource-widgets)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
