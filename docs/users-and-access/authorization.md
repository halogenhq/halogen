---
title: Authorization
description: Limit the records a user can reach, the operations they can perform and the values the panel sends or accepts.
type: explanation
related:
  - users-and-access/policies
  - users-and-access/tenancy
  - forms/expressions
  - testing/authorization
---

A resource can let everyone on the team list products while reserving catalog changes for admins.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/1]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/policies/products.go#users-and-access/authorization/1]{meta='title="policies/products.go"'}

Bind the policy to the resource with :rust[`policy = ProductPolicy`]:go[`Policy`]. Missing required [abilities](policies.md#resource-abilities) :rust[fail compilation]:go[stop the panel at boot]. Halogen checks the operation again on submission. If a user loses permission while editing, the save fails.

## Policies and scopes

Suppose staff can read orders only for stores they manage. Three decisions matter.

1. The [panel](index.md#panel-access) admits staff.
2. The scope excludes orders from other stores. A direct request for one returns `404` before a record check runs.
3. The policy decides which operations staff can perform on a reachable order. A refusal normally gives `403`. Use :rust[`Access::deny_as_not_found`]:go[`auth.DenyAsNotFound`] to return `404`.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/authorization-1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/order-policy/admin/orders.go#users-and-access/authorization/authorization-1]{meta='title="admin/orders.go"'}

:::rust
An ability may return a boolean or `Access`, directly or in a `laravel::Result`. Use `Access::deny` to give a reason. Both synchronous and asynchronous methods work.
:::

:::go
An `auth.Ability` returns `nil` to allow access. Use `auth.Allow` for a condition or `auth.Deny` for a refusal with a reason. Propagate database errors.
:::

Use :rust[`OrderPolicy::ship`]:go[`ShipOrder`] in the shipping action's :rust[`authorize`]:go[`Authorize`] to check that the order is still open.

Filament offers `deleteAny` for a whole selection. Halogen checks each record because permission can differ between orders in one selection. Account for the cost of any queries in that check.

### Validation by user [#add-user-dependent-validation]

When a user may edit an order but may choose only some statuses, add :rust[`rules`]:go[`RulesFunc`] to the resource. The callback gets the stored order on Edit and :rust[`None`]:go[`nil`] on Create. Its rules supplement the field's own rules. A rule targeting a missing form field stops boot.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/orders.go#users-and-access/authorization/2]{meta='title="admin/orders.go"'}

## Scopes [#scoping]

### Reachable records

Narrow the supplied query with :rust[`ResourceHooks::query`]:go[`QueryFunc`]. Lists, searches, record URLs and writes start there. A filter or tab only changes what the user has chosen to list. Anyone can remove a filter or open a bookmark.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/scoping-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/scoping/admin/products.go#users-and-access/authorization/scoping-1]{meta='title="admin/products.go"'}

Register the related resource in the same panel for a relationship select. Halogen checks the submitted key against the related records the user can reach.

### Reuse the scope in your own code

Start counts and reports from :rust[`ProductResource::scoped_query(user)`]:go[`Products().ScopedQuery(ctx)`]. A fresh model query can count records the user can't see. A [tenant-owned resource](tenancy.md#ownership) needs the current tenant too.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/scoping-2]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/scoping/admin/stock.go#users-and-access/authorization/scoping-2]{meta='title="admin/stock.go"'}

The scope leaves out the list's search and filters. In a [resource widget](../resources/widgets.md#retain-scope-and-current-filters), narrow the model query with :rust[`Context::scope`]:go[`Context.Scope`]. Read :rust[`table_query()`]:go[`TableQuery()`] on the list page to apply its search, filters and tab too.

## Fields [#field-authorization]

A user may read a customer without permission to see their phone number. Apply the ability wherever the number appears, including columns and entries. A navigation setting, a responsive layout or an expression evaluated in the browser can't protect a value already sent.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/authorization-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/order-policy/admin/customers.go#users-and-access/authorization/authorization-2]{meta='title="admin/customers.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Visibility | `visible_for` | `VisibleFor` | Omits the component and value on denial. |
| Editing | `editable_for` | `EditableFor` | Leaves a denied field visible and read-only. |
| Server assignment | `Hidden::fill_on_create` | `NewHidden`, `FillOnCreateFunc` | Sets a value on Create without taking it from the browser. |
| Form lock | `form_locked` | `FormLockedFunc` | Supplies a reason to prevent saves. |
| Read-only table | `read_only_for` | `ReadOnlyFor` | When the check succeeds, removes selection and actions and refuses action requests. |

Staff can see an order's status even if only admins can set it. A field denied by either ability skips validation and assignment, including a Create default. :rust[`dehydrated_when_hidden`]:go[`DehydratedWhenHidden`] can keep a value hidden by an [expression](../rust/forms/expressions.md). It can't override an ability.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/orders.go#users-and-access/authorization/field-authorization-1]{meta='title="admin/orders.go"'}

Apply visibility to one shipment field or to the section containing all the restricted fields.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/orders.go#users-and-access/authorization/field-authorization-2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/orders.go#users-and-access/authorization/field-authorization-3]{meta='title="admin/orders.go"'}

For a value every order needs, such as the time it was placed, assign it on the server.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/orders.go#users-and-access/authorization/field-authorization-4]{meta='title="admin/orders.go"'}

### Lock a form

Return a reason for delivered orders and :rust[`None`]:go[an empty string] for editable ones. A submission against a locked record fails with `409`. Deletion and record actions have separate checks.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/orders.go#users-and-access/authorization/field-authorization-5]{meta='title="admin/orders.go"'}

## Named abilities [#list-the-abilities-that-the-panel-checks]

Use `Owner::method` for grants, with an identifier for the owner and a snake_case method. For example, `ProductPolicy::view_cost` lets a role control a cost field.

:::rust
`ability!` uses the last two path segments. A bare function passed to a setter or a closure runs without a grant check. A page's `policy` needs two segments for a name. Set `OWNER` on custom pages, handlers and dashboards. Deriving `Action` supplies `ActionName::OWNER`.
:::

:::go
Use `ability.New` or `ability.NewRecord` to name a setter's check. A plain function runs without a grant check. `Policy.Owner` defaults to the model name followed by `Policy`. A schema page can override its access name with `AccessAbility`.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/named-ability]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/products.go#users-and-access/authorization/named-ability]{meta='title="admin/products.go"'}

A custom action has a name such as `MarkAsShipped::authorize`. Built-in delete actions use the resource policy. The panel rejects malformed names and different checks under the same name at boot. Reuse the same check or choose another owner.

List the registered panel's checks with :rust[`Panel::abilities`]:go[`Panel.Abilities`]. Group them by the localized label of the panel, resource or page. Store grants by the ability name, so a translated label never changes a grant. :rust[`Panel::allows`]:go[`Panel.Allows`] answers user-only questions. A check needing a record, or one the panel doesn't recognize, returns :rust[`None`]:go[`nil`].

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/3]{meta='title="src/admin/access.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/access.go#users-and-access/authorization/3]{meta='title="admin/access.go"'}

:::rust
Read `subject()` and `label()` from `PanelAbility`. Its `ability()` returns the `PolicyAbility` with `name()` and `takes_record()`.
:::

:::go
`PanelAbility` gives the `Subject`, `Slug` and `Label` with the embedded `PolicyAbility`'s `Name` and `TakesRecord`.
:::

### Answer before the policies

Register :rust[`Panel::authorize_with`]:go[`Panel.AuthorizeFunc`] to consult grants first. Panel and plugin hooks run in registration order. The first hook to answer wins. Return :rust[`Some(true)` to allow, `Some(false)` to deny or `None`]:go[a pointer to `true` to allow, a pointer to `false` to deny or `nil`] to defer. A grant can bypass a record's policy, so defer when the decision needs that record.

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/panel.go#users-and-access/authorization/4]{meta='title="admin/panel.go"'}

Hooks can't widen a query. Guests skip them. So do read-only table checks and [required second factors](mfa.md), since denying a restriction would lift it. Admission runs before tenant selection. Defer tenant grants when :rust[`tenancy::id()`]:go[`tenancy.ID`] has no tenant.

Add a role editor to the users resource through :rust[`Panel::resources_with`, matching `ResourceIdentity::slug` or `model()`]:go[`Panel.ResourcesFunc`, matching `resource.Labels().Slug`].

## Guests [#guest-access]

Enable :rust[`guest_access`]:go[`GuestAccess`] on the host panel. Open only the catalog's list and View page. View shows the infolist or, without one, the form read-only. Check every value in the response as a guest.

:::rust
Use `Option<&User>` on `view_any`, `view` and the query. A method requiring `&User` denies guests without running. Return `halogen::reaches_nothing(query)` to expose no rows.
:::

:::go
Use `GuestViewAny` and `GuestView` with `auth.GuestAbility`. Both the ability and `QueryFunc` receive a nil user for a guest. A regular `auth.Ability` denies guests without running.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/guest-access-1]{meta='title="src/admin/resources/catalog.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/guest-access/admin/catalog.go#users-and-access/authorization/guest-access-1]{meta='title="admin/catalog.go"'}

Guests get no selection, actions, saved views, widgets or relationship filters. Writes and the dashboard still require login. Exercise both a public URL and a protected one.

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/authorization.rs#users-and-access/authorization/guest-access-3]{meta='title="tests/catalog.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/guest-access/tests/catalog_test.go#users-and-access/authorization/guest-access-3]{meta='title="tests/catalog_test.go"'}
