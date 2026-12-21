---
title: Resource, relationship and tenancy boot errors
description: Match a panel's boot error for a resource, page, relation, record page, nesting or tenant to the declaration that fixes it.
type: reference
related:
  - reference/boot-errors
  - getting-started/how-it-works
  - users-and-access/tenancy
  - resources/relation-managers
prerequisites:
  - getting-started/how-it-works
---

Find the message that the panel's `Register` reported, then correct the declaration it names. The examples use Shop's names, and your report names your own panels, slugs and columns. [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety) explains when these checks run, and [Diagnose a failed boot](boot-errors.md) shows the whole report.

`laravel.New` puts `laravel: the package *halogen.Panel[shop/models.User]: ` before the report's first line, which the messages below leave out. A message names its declaration by its panel and its slug, as `the admin panel's products resource`, `the admin panel's stock-report page` or `the admin panel's dashboard at "/reports"`. A schema page's own checks name it by its slug alone, as `the settings page`. A field's message follows the path to the field through the form's layout, as `its form: the form's component 1: `.

## Slug spelling

```text
halogen: the admin panel's media/cafés page: its slug "media/cafés" isn't in kebab case: use lowercase letters and digits between single dashes, such as reports
```

Every slug is lowercase ASCII letters and digits joined by single dashes. Go accepts any string in a `Slug` setter, so the boot checks each one: a resource's, whose message [Compiler diagnostics](compile-errors.md#slug-spelling) quotes, a schema page's, a custom page's, a dashboard's and a cluster's. A custom page's slug may hold several segments, and the boot checks each of them.

```text
halogen: the "Settings" page's slug "Settings" isn't in kebab case: set one with Slug, such as "settings"
```

## Slugs, paths and labels

### Two resources share a slug

```text
halogen: the admin panel has two resources with the slug orders: give one another with Slug
```

A custom page, a schema page or a dashboard at a resource's slug fails too:

```text
halogen: the admin panel's orders page has the slug orders of the admin panel's orders resource, so only one would be reachable: give each its own
```

```text
halogen: the admin panel has a resource or another dashboard at /orders: give the dashboard another slug
```

Give each resource, page and dashboard a slug of its own, so that every route stays reachable. A schema page reports any slug that a resource, another page or the panel's own path takes with one message: `the store/settings page's slug is taken by a resource, another page or the panel's own path: give it another with Slug`.

### A slug that the panel's own routes take

```text
halogen: the admin panel's uploads resource has the slug uploads, one of the panel's own paths, whose routes would answer in its place: give it another
```

The panel's own routes answer before a resource's or a custom page's, so the boot refuses a slug whose first segment is one of theirs, in any letter case:

| Area | Segments |
|---|---|
| Signing in and the account | `login`, `register`, `forgot-password`, `reset-password`, `logout`, `auth`, `password`, `confirm-password`, `verify-email`, `email-change`, `multi-factor-authentication`, `impersonation` |
| The panel's endpoints | `uploads`, `database-notifications`, `queued-runs`, `global-search`, `activity`, `lang`, `locale`, `user-menu`, `tenant-menu`, `broadcasting`, `csp-reports`, `ready`, `manifest.webmanifest` |
| Tenants | `new`, where a member registers a tenant |
| The integrations | `mcp`, `oauth`, `access-tokens`, `ai-clients`, `assistant`, `screens`, and `api`, where the [HTTP API](../../integrations/http-api.md#enable-the-api) answers |

The slugs that `LoginRouteSlug`, `RequestPasswordResetRouteSlug`, `ResetPasswordRouteSlug` and `RegistrationRouteSlug` give the guest pages are taken as well. Choose a slug outside them, such as `files` for an uploads resource. See [Choose a path](../../resources/labels-and-urls.md#choose-a-path) for the slug rules.

### An empty label

```text
halogen: the admin panel's orders resource has an empty label on the action mark-as-shipped: give each a label, as in Label("Publish")
```

The boot checks the label of every action of a resource, a relation manager, a page and a dashboard, and of the fields in each action's modal, and lists the empty ones in one message. Give the action words with `Label`, or a key of one of your catalogs. A field, a column and a filter take their labels from their columns' names when you set none.

A model label from a catalog derives no plural, and a plural from a catalog derives no navigation label, so give the next one as well:

```text
halogen: the admin panel's products resource: its model label from a catalog derives no plural: give PluralModelLabel too
```

### A login page's slug

```text
halogen: the admin panel: the login page's slug "sign/in" isn't one path segment of letters, digits, - and _
```

Give `LoginRouteSlug` one path segment, such as `sign-in`, in place of a path of several. `RequestPasswordResetRouteSlug`, `ResetPasswordRouteSlug` and `RegistrationRouteSlug` take one segment too, and report it with the same message.

### A home dashboard and a home URL

```text
halogen: the admin panel has a home dashboard and a HomeURL, which both claim the panel's own path: give the dashboard a slug, or drop the HomeURL
```

Choose one destination for the panel's root: give the dashboard a slug in `NewDashboard`, or remove `HomeURL`. With `HomeURLFunc`, the message names that setter. Two dashboards without a slug fail as well:

```text
halogen: the admin panel has 2 dashboards at its home: give each but one a slug
```

### A dashboard without a title

```text
halogen: the admin panel's dashboard at "/reports": it is at reports and has no title, which its page and sidebar item show: give it one with Title
```

Give a dashboard with a slug a `Title`, words or a catalog's label, which its page and its sidebar item show. The home dashboard's heading falls back to the panel's translated **Dashboard**.

### A custom page without a title

A custom page's title is its definition's `Title(ctx)` method, which runs on each request in the request's locale, so the boot has no title to check. Return the page's words from `Title`, or set them for one panel with `NewCustomPage(page).Title(...)`, which takes words or a catalog's label. [Integrate a custom page](../../panels/pages.md#custom-pages) declares one.

### A custom page's component

```text
halogen: the admin panel's stock-report page: its component is empty: give it the name that the asset module registers
```

```text
halogen: the admin panel's stock-report page: its component Halogen/StockReport is in Halogen's own Halogen/ namespace: give it a name of its own
```

Return from the definition's `Component` method the name that your asset module registers, outside Halogen's `Halogen/` namespace.

## Relationships

### A relationship to a model without a resource

```text
halogen: the admin panel's products resource: its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

Register the related model's resource on this panel. Its policy and its `QueryFunc` bound the records that the select offers, and a write chooses among them.

### A page's relationship to a model without a resource

```text
halogen: the admin panel's store/settings page: its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

The same check covers a schema page's form and a dashboard's filters, the home one named `the admin panel's home dashboard`. Register the related model's resource on the panel. A schema page's table comes from a `SourceTable`, which reads its own rows and needs no resource, and [Tables backed by a source](boot-tables.md#tables-backed-by-a-source) lists its checks.

A record page's selects stay out of this check. Their options answer `403` until the panel registers the related model's resource, so register it with the record page.

### A relation manager of a model without a resource

```text
halogen: the admin panel's customers resource's orders relation manager: the panel has no resource of Order, whose policy and scope bound the manager's records: register one
```

Register the managed model's resource on this panel before you add its [relation manager](../../resources/relation-managers.md).

### An option form the related resource can't save

`CreateOptionForm` and `EditOptionForm` open the related resource's own form. `CreateOptionFormWith` opens a form of its own over the related model. Each saves through the related resource's create or save, under its policy, validation, hooks and events. The option form shows to a user whom the related resource lets list its records, and a create form to one whom it lets create them.

A form of its own reads its options, uploads and live fields through the related resource's own form, and a create through it leaves the other columns as they are. So the boot refuses a field that the resource's form lacks, and a required column that the resource's form fills on a create and this form leaves out:

```text
halogen: the admin panel's products resource: its category_id select creates a record through a form that the categories resource can't save: the resource's own form has no field description, which it could save
```

```text
halogen: the admin panel's products resource: its category_id select creates a record through a form that the categories resource can't save: it leaves out slug, whose column the model requires and the resource's own form fills on a create: add the field
```

Give that form only fields of the related resource's own form, and each required one of them that a create fills. Make a required column's field `Required`, or give it a `Default`, as the resource's own form must.

The boot also refuses an option form on a select that chooses no related record, an edit among several, and a form of another model than the select's records:

```text
the status select has an option form, which creates or edits a related record: call Relationship
```

```text
the tags select chooses several records, whose EditOptionForm can't tell which to edit: keep CreateOptionForm
```

```text
the category_id select's CreateOptionFormWith builds a form of models.Product, but the select chooses records of models.Category: take a *Category
```

### A layout that can't edit its related record

```text
halogen: the admin panel's orders resource: its form edits the customer relationship's record and writes its foreign key customer_id too, which would relate another record: keep the layout or the field
```

A [layout over a related record](../../forms/sections.md#edit-one-related-record) is the one field of its form that relates the record. Remove the select or the hidden field of the foreign key, or choose an existing record with that select and drop the layout. Two layouts over one relationship fail too:

```text
halogen: the admin panel's orders resource: its form edits the customer relationship's record in two layouts: put its fields in one
```

```text
halogen: the admin panel's coupons resource: its form edits the customer relationship's record, but the one modal of a simple resource can't follow each record's policy: give the resource its own create and edit pages, or edit the record in its own resource
```

Drop `Simple` from the resource, or edit the customers in theirs. The same goes for a relation manager's form, whose modal can't follow a policy either. A repeater's items and the fields of another related record hold no such layout, and a relationship of another kind is refused with the place that edits its records:

```text
a group edits the items relationship, a has_many, but a layout edits the record of a has_one or a belongs_to: edit this one in its own resource
```

### An action's select of a model without a resource

```text
halogen: the admin panel's products resource: the change-category action's category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers
```

Register the related model's resource on this panel. The message starts with what holds the action: a resource, a relation manager, a page, the panel, the user menu, the tenant menu or a multi-factor provider.

### A relationship select over a column no relation holds

```text
halogen: the admin panel's orders resource: its form: the form's component 1: a flex row's component 1: the "Order" section's component 2: the user relationship's foreign key is user_id, not the select's customer_id column
```

`Relationship` takes a pointer to the probe's field of a belongs-to relationship whose foreign key is the select's column, as in `form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name")`. A relationship of another kind fails with `Relationship takes a belongs_to`. Choose the records of a belongs-to-many relationship with `form.NewBelongsToManySelect`.

## Pages, record pages and dashboards

A schema page's and a record page's form binds the page's data type, a struct in place of a model's row, so it has no table of its own. Its relationship selects read through the related models' resources. [Build a page from fields, tables and widgets](../../panels/pages.md#choose-related-records-and-check-unique-values) and [Add pages under a record](../../resources/record-pages.md#choose-related-records-check-unique-values-and-upload-files) show the fields that a page takes.

### A unique rule without its column

`Unique` and `UniqueWhere` check the table of the resource's model, which a page's data and an action's input have none of. A schema page's form, a record page's and an action's modal fail with the same problem:

```text
halogen: the settings page: its form can't have the unique rule of sku, which needs a table: name the column that it checks, as in UniqueIn(func(p *models.Product) *string { return &p.SKU }), or with UniqueInWhere in place of UniqueWhere
```

```text
halogen: the admin panel's products resource: its shelf record page: its form can't have the unique rule of sku, which needs a table: name the column that it checks, as in UniqueIn(func(p *models.Product) *string { return &p.SKU }), or with UniqueInWhere in place of UniqueWhere
```

```text
halogen: the admin panel's products resource: its record action 1: the receive-stock action's modal: its form can't have the unique rule of sku, which needs a table: name the column that it checks, as in UniqueIn(func(p *models.Product) *string { return &p.SKU }), or with UniqueInWhere in place of UniqueWhere
```

Give the field `UniqueIn`, whose function names the model and the column that the rule checks. On a record page, the rule leaves out the page's record when it is a record of that model. `UniqueInWhere` narrows the check with a query of the model. A dashboard's filters refuse `Unique` too, as [A dashboard filter that needs a resource](#a-dashboard-filter-that-needs-a-resource) shows.

### A page's version beside a field named version

```text
halogen: the settings page has a VersionFunc, whose version its form sends under the name of its field version: rename the field
```

A schema page with a `VersionFunc`, its own or its store's, sends the version under the name `version`, where a field of that name would overwrite it. Bind the field to another name, such as `release`. A `VersionFunc` on a page without a `SubmitFunc` checks no save, and fails too:

```text
halogen: the settings page has no SubmitFunc, so it has no save to check: remove its VersionFunc
```

### A relationship whose model is unknown

Go takes a relationship select's model from the type of its relationship's field, as `Relationship(&s.Category, "name")` takes `models.Category`, so the model is always known. The boot checks that the panel has that model's resource, as [A page's relationship to a model without a resource](#a-pages-relationship-to-a-model-without-a-resource) shows. A select whose choices come from `OptionsFunc` or `SearchResultsFunc` reads no resource.

The select's `QueryFunc` is generic over the model and the user, so Go compiles it with any pair. A resource's form, a schema page's, a record page's and a dashboard's filters check its user argument against the panel's users, on a list's items too:

```text
halogen: the settings page: its category_id field's QueryFunc narrows the options for a *Customer, but the panel's users are User: write it over *User
```

```text
halogen: the admin panel's dashboard at "/reports": its category_id field's QueryFunc narrows the options for a *Customer, but the panel's users are User: write it over *User
```

Write the function's user argument as the panel's user type, `user *models.User`.

### An option form outside a resource's form

```text
halogen: the admin panel's receive-stock page: its form can't open a modal from the category_id select, which only a resource's form does: drop CreateOptionForm, CreateOptionFormWith, EditOptionForm and TableSelect
```

```text
halogen: the admin panel's suppliers resource's products relation manager: its form can't open an option form from the category_id select, which only a resource's form does: drop CreateOptionForm, CreateOptionFormWith and EditOptionForm
```

Drop the setters from the select, which still searches its options as the user types. A resource's form alone opens an option form. The related resource's table, from `TableSelect`, opens in a relation manager's form too. The boot refuses both in a schema page's and a record page's form, among a dashboard's filters, in an action's modal and in the items of a repeater or a builder. Create and edit the related records on their resource's pages.

### A record page takes a reserved slug

```text
halogen: the admin panel's products resource: its record page "Actions" has the slug actions, which a record's own path takes: give it another with Slug
```

A record's own paths take `create`, `edit`, `action-modal`, `expansion`, `record-view`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients` under its key. Give the page another slug, such as `stock`. A relation page of the sub-navigation at one of them fails with `its relation page uses a reserved slug`.

### A record page's form that sends no state

A record page answers its show, its save and its fields' options, with no route for form state or form actions. So its form can't have a field's `AfterStateUpdated`, a step's `AfterValidation` or a server form action, whether the page has a `SubmitFunc` or not:

```text
halogen: the admin panel's products resource: its shelf record page: its form can't run the AfterStateUpdated of aisle: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state
```

Without a `SubmitFunc`, the message says `its read-only form`. A field of a list's items is named by its path, as `aisles.number`. Move the live field or the action to the resource's edit form. [Live fields outside a form that sends its state](boot-forms.md#live-fields-outside-a-form-that-sends-its-state) and [Form actions outside a form that runs them](boot-actions.md#form-actions-outside-a-form-that-runs-them) cover the other forms.

### A widget in a page's header and footer

```text
halogen: the settings page: it shows the shop-overview widget in both its header and its footer, whose data one prop would hold
```

Show each widget of a schema page once, in its `HeaderWidgets` or its `FooterWidgets`.

### A widget placed on a resource's page

```text
halogen: the admin panel's dashboard at "": its widget shop-overview is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets
```

```text
halogen: the settings page: its header widget shop-overview is placed on a resource's page with On, but a page shows each of its widgets: leave On to a resource's header and footer widgets
```

`On` chooses which of a resource's List, Edit and View pages show a header or footer widget, as [Add widgets to resource pages](../../widgets/dashboards.md#resource-widgets) shows. Remove it from the widgets of a dashboard and a schema page.

### A dashboard's widgets and the panel's

The home dashboard shows its own widgets, then the panel's `Widgets`. A panel widget gives way to a widget of the dashboard's own with its name, and `WithoutPanelWidgets` leaves out others by name, on the home dashboard alone:

```text
halogen: the admin panel's home dashboard leaves out the widget revenue-per-week, which the panel's Widgets don't add
```

```text
halogen: the admin panel's dashboard at "/reports" leaves out the panel's widget shop-overview, which only the home dashboard shows: drop its WithoutPanelWidgets
```

A widget's name is its type's name in kebab case, unless its `Name` method gives another, and two widgets of one dashboard can't share one. The panel's `Widgets` need a home dashboard to show on:

```text
halogen: the admin panel's widgets show on its home dashboard, which it has none of: add one with Dashboards
```

### A dashboard filter that needs a resource

```text
halogen: the admin panel's dashboard at "": its filters can't have the unique rule of number, which needs a table
```

```text
halogen: the admin panel's home dashboard: its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

Remove `Unique` from the dashboard's filters, which have no table to check, and register the resource of each model that a filter's relationship select chooses from. The filters refuse `AfterStateUpdated`, uploads and server form actions too, since a dashboard runs none of them.

### A conditional relation manager used as a page

Go accepts a relation manager with `VisibleFunc` as a page of the record's sub-navigation, through `SubNavigation.Relation`. The sub-navigation leaves out its item on the records that `VisibleFunc` refuses, and its page answers `404` on them. Keep it a tab of `RelationManagers` when the record's page should show it beside the record.

### Duplicate sub-navigation pages

```text
halogen: the admin panel's orders resource: its sub-navigation lists edit twice
```

List each page of `RecordSubNavigation` once. A resource that the sub-navigation lists must nest under the record's resource:

```text
halogen: the admin panel's orders resource: its sub-navigation lists the tags resource, which doesn't nest under it: nest it with ParentResource
```

## Navigation

The panel's navigation items and clusters report in [Navigation and clusters](boot-configuration.md#navigation-and-clusters). The boot checks a resource's `NavigationParentItem` with them:

```text
halogen: the tags resource's item is under the orders resource's, which is in another group: give both one NavigationGroup
```

```text
halogen: the tags resource's item is under the categories resource's, which is itself under another: nest one level deep
```

An item under itself, or under a resource that the panel doesn't register, fails as well, and each message names the item and the fix. A cluster's member and a nested resource have no sidebar item of their own: the cluster's item or the parent record's sub-navigation stands for them, and the panel leaves their `NavigationParentItem` out of the sidebar.

## Tenancy

### A resource that doesn't say whose its records are

```text
halogen: the shops panel's orders resource doesn't say which tenant owns its records: name what holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope
```

Name what holds each record's tenant with `TenantOwnershipRelationship`, or share the records between every tenant with `WithoutTenantScope`. A resource with both fails with `keep TenantOwnershipRelationship or WithoutTenantScope`. [Assign tenant ownership to records](../../users-and-access/tenancy.md#ownership) compares the declarations.

### A tenant-owned resource in a panel without those tenants

```text
halogen: the admin panel's coupons resource's records belong to tenants, and the admin panel has none: name them with Tenant, or remove its TenantOwnershipRelationship
```

```text
halogen: the shops panel's suppliers resource is owned through stores, which links Store, and the panel's tenants are Team
```

Give the panel the resource's tenant model with `Tenant[models.Store]()`, or register the resource on a panel whose tenants own its records. A tenant column whose type differs from the type of the tenants' key fails as well.

### A field, column or filter over the tenant's column

```text
halogen: the shops panel's coupons resource: its form field store_id writes the column store_id, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field
```

```text
halogen: the shops panel's coupons resource: its column store_id searches the column store_id, which holds the record's tenant: the list already keeps to the request's tenant, so drop the column's search
```

```text
halogen: the shops panel's coupons resource: its filter store filters by the column store_id, which holds the record's tenant: the list already keeps to the request's tenant, so remove the filter
```

Remove the fields, the editing and searching of columns, and the filters over the tenant's key or the join table that owns the records: the request's tenant supplies them. A select or a filter of the tenant model itself fails too.

### Ownership through a parent

```text
halogen: the shops panel's orders resource: its TenantOwnershipRelationship: it's owned through items, a has_many relationship: a record is owned through the one parent record that a belongs_to relationship names, or the tenants that a belongs_to_many relationship links
```

```text
halogen: the shops panel's order-items resource is owned through order, and no resource of the panel owns Order's records for a tenant: give its Order resource TenantOwnershipRelationship
```

```text
halogen: the shops panel's order-items resource: it checks that product_id is unique across every tenant, since its records are owned through order: own them by a column of the tenant's key, or narrow the check with UniqueWhere
```

Own the records through a belongs-to parent whose resource a tenant owns. For a unique value under a parent, narrow the check with `UniqueWhere`, or own the records by a column of the tenant's key. Parents that lead back to the resource fail with `owned through parents that come back to it`.

### Tenants with guest access

```text
halogen: a guest belongs to no tenant: drop GuestAccess from the panel with tenants
```

Remove `GuestAccess` from a panel with tenants: its pages answer under a tenant, and a guest belongs to none.

### Tenant settings without tenants

```text
halogen: the admin panel: it sets TenantMenuItems without tenants: name them with Tenant
```

Give the panel its tenant model with `Tenant` before the settings of its tenants: `TenantSlugAttribute`, `TenantRoutePrefix`, `TenantDomain`, `TenantMiddleware`, `TenantMenuItems`, `TenantRegistration`, `TenantProfile`, `TenantBillingProvider`, `TenantBillingRouteSlug` and `RequiresTenantSubscription`. The boot reports each one that the panel sets.

### A slug attribute of another model

```text
halogen: the shops panel: its tenant slug attribute is a column of Product, and its tenants are Store
```

Pass a column of the tenant model, as in `TenantSlugAttribute(func(s *models.Store) *string { return &s.Slug })`.

### A tenant menu item without a URL

```text
halogen: the shops panel's tenant menu: the Style guide user menu item leads nowhere: set its URL or URLFunc
```

Give the item the URL it leads to, as in `navigation.NewMenuItem("Style guide").URL("/style-guide")`, or a `URLFunc`. The two menus check their items alike, so the message says user menu item.

### Duplicate tenant menu actions

```text
halogen: the shops panel's tenant menu has the action switch-store twice: show it once
```

Add each action to `TenantMenuItems` once.

### A tenant route prefix with several segments

```text
halogen: the shops panel: the tenants' route prefix "stores/current" isn't one path segment of letters, digits, - and _
```

Give `TenantRoutePrefix` one segment, such as `stores`.

### An invalid billing slug

```text
halogen: the shops panel: the tenants' billing route slug "account/billing" isn't one path segment of letters, digits, - and _
```

Give `TenantBillingRouteSlug` one segment, such as `billing`.

### A tenant domain

```text
halogen: the shops panel: its tenant domain "shop.example.com" isn't a host with one {tenant} label, such as {tenant}.example.com
```

```text
halogen: the shops panel: it answers its tenants on their own hosts with TenantDomain, where TenantRoutePrefix has no path to shape: remove it
```

Give the host one `{tenant}` label, remove `TenantRoutePrefix` and `TenantSlugAttribute`, and find the tenants by their model's route key, which its `RouteKeyName` method sets. [Serve tenants on their own domains](../../users-and-access/tenant-pages.md#domains) sets one up.

### A subscription that nothing confirms

```text
halogen: the shops panel: the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with TenantBillingProvider
```

Register a billing provider that confirms the subscription, as [Require a tenant subscription](../../users-and-access/tenant-pages.md#billing) shows. The message names the panel and each resource and page whose `RequiresTenantSubscription` or `WithoutTenantSubscription` says whether one is required.

### A billing provider for another model

```text
halogen: the shops panel: its billing provider bills Customer, and its tenants are Store
```

Implement `tenancy.BillingProvider` for the panel's tenant model, `models.Store`.

### A billing slug taken by another page

```text
halogen: the shops panel: its tenants' billing route slug orders is a resource's or a page's: give it another with TenantBillingRouteSlug
```

Choose a billing slug that no resource or page takes.

## Nested resources

### A nested slug shadows a record route

```text
halogen: the admin panel's create resource has the slug create, which a record's own path takes under its parent: give it another with Slug
```

Choose a slug outside the parent record's own paths, `create`, `edit`, `action-modal`, `expansion`, `record-view`, `columns`, `fields`, `actions`, `action-downloads`, `relations`, `discussion`, `access-tokens` and `ai-clients`, such as `items`. Two resources nested under one parent can't share a slug either.

### A nested resource under a nested resource

```text
halogen: the admin panel's item-reviews resource nests under the order-items resource, which nests under another: nest it under a resource of the panel's own
```

The panel binds a nested resource's parent from a resource with pages of its own, so a resource nests one level deep. Nest it under a resource that the panel registers at the top level, or show its records in a relation manager of the nested resource. A parent that the panel doesn't register fails with `register it before`.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Assign tenant ownership to records](../../users-and-access/tenancy.md#ownership)
- How-to: [Nest a resource under its parent](../../resources/relation-managers.md)
- How-to: [Add widgets to resource pages](../../widgets/dashboards.md#resource-widgets)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
