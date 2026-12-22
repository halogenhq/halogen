---
title: Resource boot errors
description: Fix conflicting routes, missing related resources, page declarations, dashboard widgets and tenant ownership.
type: reference
related:
  - reference/boot-errors
  - reference/boot-forms
  - resources/labels-and-urls
  - resources/relation-managers
  - users-and-access/tenancy
---

Find the words after the resource name in the [boot report](boot-errors.md).

## Slug spelling

| Message | Cause and fix |
|---|---|
| `isn't in kebab case` | Use lowercase ASCII letters and digits separated by single dashes, as in `media-files`. |
| :rust[`share the slug`]:go[`two resources with the slug`] | Give each resource its own slug. |
| `one of the panel's own paths` | Replace reserved paths such as `uploads`. |
| `has an empty label` | Supply text with :rust[`label`]:go[`Label`]. |
| `login page's slug` … `isn't one path segment` | Use `sign-in` instead of `sign/in`. |
| `both claim the panel's own path` | Give the home dashboard a slug or remove the home URL. |
| `has no title` | Set :rust[`title`]:go[`Title`] on the non-home dashboard. |
| :rust[`COMPONENT` … `is empty`]:go[`its component is empty`] | Name the component registered by the asset module. |
| `in Halogen's own` … `namespace` | Move the component outside `Halogen/`. |

:::rust
`has an empty title` means the custom page needs a nonempty `title`.
:::

:::go
| Message | Cause and fix |
|---|---|
| `page's slug "Settings" isn't in kebab case` | Set `Slug("settings")`. |
| `so only one would be reachable` | Separate the page and resource slugs. |
| `page's slug is taken` | Move the schema page off the occupied path. |
| `a resource or another dashboard at` | Give the dashboard another slug. |
| `dashboards at its home` | Keep only one empty slug. |
| `model label from a catalog derives no plural` | Supply `PluralModelLabel` too. |
:::

## Relationships

The related resource supplies scope and policy. Register it on this panel.

| Message | What needs the resource |
|---|---|
| :rust[`resource's` … `relates to a model that the panel has no resource for`]:go[`field relates to models.Category, which the panel has no resource of`] | Resource form choices |
| :rust[`page's` … `relates to a model`]:go[`settings page` … `field relates to`] | Schema page choices |
| :rust[`relation manager` … `manages records of a model`]:go[`relation manager` … `no resource of Order`] | Related records |
| :rust[`action` … `relates its`]:go[`action's` … `field relates to`] | Action modal choices |

:::rust
| Message | Cause and fix |
|---|---|
| `table lists the records of a model` | Register the resource that supplies the page's rows. |
| `record page` … `relates to a model` | Register the resource that supplies the choices. |
:::

:::go
For `home dashboard` … `field relates to`, register the filter's related model.
:::

### Editing related records

| Message | Cause and fix |
|---|---|
| `creates a record through a form` … `can't save` | Keep option fields within the related resource's form. |
| `writes its foreign key` … `too` | Keep the related layout or the key field. |
| `record in two layouts` | Put the related fields together. |
| `one modal of a simple resource` | Give the resource separate Create and Edit pages. |
| :rust[`no` … `#[belongs_to]` … `relation`]:go[`relationship's foreign key is`] | Bind the select to the relationship's actual foreign key. |

:::go
| Message | Cause and fix |
|---|---|
| `it leaves out slug` | Include every required field in the option form. |
| `select has an option form` | Set `Relationship` to identify the related model. |
| `Relationship takes a belongs_to` | Choose a belongs-to relation for a single key. |
| `EditOptionForm can't tell which to edit` | Keep only `CreateOptionForm` on a multiple select. |
| `CreateOptionFormWith builds a form of` | Accept the selected model's probe. |
| `a layout edits the record of a has_one or a belongs_to` | Edit a collection in its own resource. |
:::

## Pages and dashboards

| Message | Cause and fix |
|---|---|
| :rust[`unique` … `rule needs a table`]:go[`unique rule` … `needs a table`] | Name the checked column with :rust[`unique_in`]:go[`UniqueIn`] on a schema page. |
| `record page` … :rust[`can't show`]:go[`unique rule`] | Name the model column explicitly here too. |
| :rust[`an action's input has no table`]:go[`action's modal` … `unique rule`] | Use the same explicit column in the modal. |
| `under the name of its field` … `version` | Rename the field to protect the version token. |
| :rust[`has no` … `submit` … `to save`]:go[`has no SubmitFunc`] | Add a submit handler or remove the version check. |
| :rust[`a page serves no option form`]:go[`can't open a modal from`] | Create options on the related resource. |
| :rust[`form opens no option form`]:go[`can't open an option form`] | Remove create and edit option forms from the relation manager. |
| :rust[`takes the path of one of the record's own routes`]:go[`which a record's own path takes`] | Replace the record page slug, for example `actions` with `history`. |
| `in both its header and its footer` | Place the widget once per page. |
| `but a dashboard shows each` | Remove :rust[`on`]:go[`On`] from dashboard widgets. |
| `but a page shows each` | Remove the resource placement from schema page widgets too. |
| `leaves out the widget` | Exclude only widgets the panel adds. |
| `only the home dashboard shows` | Remove :rust[`without`]:go[`WithoutPanelWidgets`] from other dashboards. |
| `filters can't have` … `unique` | Remove uniqueness from dashboard filters. |
| `sub-navigation lists` … `twice` | Keep each destination once. |

:::rust
| Message | Cause and fix |
|---|---|
| `its related model is unknown` | Give the page select a known model or supply choices directly. |
| `filters can't have` … `related model is unknown` | Supply dashboard choices directly. |
| `a page serves no table to choose from` | Remove `table_select` and use search. |
| `home dashboard shows each of the panel's widgets` | Drop `on` from panel widgets. |
| `share the name` | Avoid a shared prop with `#[widget(name = "stock-overview")]`. |
| `relation page` … `is_visible` | Show the conditional manager as a `relation_managers` tab. |
| `shapes an item` … `cluster's sub-navigation` | Remove the member's parent or active icon. |
| `navigation = false` … `leaves out` | Remove settings for the hidden item. |
| `nested resource has none` | Remove its navigation parent. |
:::

:::go
| Message | Cause and fix |
|---|---|
| `page` … `QueryFunc narrows the options` | Take the panel's user type in the callback. |
| `dashboard` … `QueryFunc narrows the options` | Match the filter user type too. |
| `form can't run the AfterStateUpdated` | Move the hook off the record page. Even a submitting record page sends no live state. |
| `relation page uses a reserved slug` | Choose an unused segment. |
| `which doesn't nest under it` | Set `ParentResource` before adding the child to sub-navigation. |
| `in another group` | Give parent and child the same `NavigationGroup`. |
| `itself under another` | Nest navigation only one level deep. |

`widgets show on its home dashboard, which it has none of` describes missing content. The panel boots without displaying its `Widgets`. Add a dashboard with an empty slug through `Dashboards`.
:::

## Tenancy

| Message | Cause and fix |
|---|---|
| :rust[`doesn't say whose its records are`]:go[`doesn't say which tenant owns its records`] | Set :rust[`tenant` and `tenant_ownership_relationship`]:go[`TenantOwnershipRelationship`]. Use :rust[`without_tenant_scope`]:go[`WithoutTenantScope`] only for shared records. |
| :rust[`panel has no tenants`]:go[`records belong to tenants`] | Register :rust[`tenant::<Store>()`]:go[`Tenant`] on the panel. |
| `panel's tenants are` | Match the ownership model to the panel. |
| `form field` … `holds the record's tenant` | Remove the field. The panel assigns ownership. |
| `searches the column` … `tenant` | Exclude the tenant key from search. |
| `filters by the column` … `tenant` | Remove the redundant filter. |
| :rust[`isn't a` … `#[belongs_to]` … `relation`]:go[`owned through` … `a has_many`] | Use the belongs-to relationship to one parent. |
| :rust[`owned through` … `panel has no resource`]:go[`no resource of the panel owns`] | Register the tenant-owned parent resource. |
| `across every tenant` | Use a direct tenant key or scope uniqueness yourself. |
| `guest belongs to no tenant` | Disable guest access. |
| `without tenants` | Register tenants before configuring them. |
| `tenant slug attribute` | Pick a column on the tenant model. |
| :rust[`tenant menu item has no URL`]:go[`tenant menu` … `leads nowhere`] | Give the item a URL. |
| `tenant menu has the action` … `twice` | Keep one trigger. |
| `route prefix` … `one path segment` | Use `stores`. |
| `billing route slug` … `one path segment` | Use `billing`. |
| `isn't a host with one` … `label` | Use `{tenant}.example.com`. |
| `has no path to shape` | Remove the route prefix for tenant domains. |
| `no billing provider confirms` | Set :rust[`tenant_billing_provider`]:go[`TenantBillingProvider`] for subscription checks. |
| `billing provider bills` | Match the provider's model to the tenant. |
| :rust[`billing page is at`]:go[`billing route slug` … `is a resource's`] | Pick a free :rust[`tenant_billing_route_slug`]:go[`TenantBillingRouteSlug`]. |

:::go
`keep TenantOwnershipRelationship or WithoutTenantScope` means the resource declares both. Choose one.

`owned through parents that come back to it` means ownership is circular. Give one parent a direct tenant key.
:::

## Nested resources

| Message | Cause and fix |
|---|---|
| :rust[`one of its parent record's own routes`]:go[`a record's own path takes under its parent`] | Replace `create` with a free slug such as `items`. |
| :rust[`which is nested itself`]:go[`which nests under another`] | Nest under a top-level resource. |
