---
title: Authorize a resource
description: Authorize resource operations with policies, name and list every ability that the panel checks, answer them before the policies, and handle denials.
type: how-to
related:
  - resources/scoping
  - users-and-access/policies
  - forms/field-authorization
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: Resource authorization
---

Let staff browse the catalog while only admins change it. A [policy](../concepts/authorization.md) decides which operations a user can perform, and a [query scope](scoping.md) decides which rows they can reach.

## Declare operation abilities

Set `policy = ProductPolicy` on the [resource](../../resources/definition.md). This policy lets everyone on the panel list products, and its other three methods call `keeps_catalog`, so staff get the same reason for each refusal.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/1]{meta='title="src/models/product.rs"'}

An ability returns `bool`, `Access` or a `laravel::Result` wrapping either, and runs synchronously or asynchronously. `Access::deny` gives a specific message. A missing required method fails to compile.

## Match abilities to requests

| Method | Where Halogen checks it |
|---|---|
| `view_any(user)` | Navigation, the List page and its requests |
| `create(user)` | Opening and submitting Create, modals included |
| `update(user, record)` | Opening and submitting Edit, and View for a policy without `view` |
| `view(user, record)` | View, when the policy declares it |
| `delete(user, record)` | A single deletion and each record of a bulk deletion |
| `restore`, `force_delete` | Recovery and permanent deletion, which a resource with soft deletes requires |
| `export(user)` | The export, after `view_any`. Every user whom `view_any` allows has it by default. |
| `import(user)` | The import. Defaults to `create`, or to `view_any` for an import that only updates records. |

A [relation manager](../../resources/relation-managers.md)'s export and import ask the policy of its records' resource, with the same defaults. An order's items manager that exports asks `OrderItemPolicy::export`, whether or not the order items resource exports.

Halogen leaves out the controls of denied operations. A direct visit to a denied page answers `403`. A refused write keeps the input and shows the reason. A record outside the query scope answers `404`, even when the policy would allow it.

## Add user-dependent validation

Use `rules` when a user may edit an order but can't choose every status. Staff get a field error when they submit `Cancelled`, and admins get no extra rule.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/2]{meta='title="src/admin/resources/orders.rs"'}

`rules` takes the user and the stored order, which is `None` on Create. Its `Rules<Order>` add to the select's required rule. The boot refuses a rule for a field that the form lacks. Use `Hidden::fill_on_create` for a value that the server supplies.

## Cover related operation paths

Fields check `visible_for` and `editable_for`, as [field authorization](../forms/field-authorization.md) shows. `Table::read_only_for` removes selection and actions for the users it matches, and refuses their action requests. [A form lock](../../resources/pages.md#control-changes-to-an-order) stops saves with a reason.

A custom action checks its own `authorize`, and a [record page](../../resources/record-pages.md) its own `policy` when it names one. A relationship select that creates a record uses the related resource's policy, validation and write hooks. Test each route with a user who lacks access.

## List the abilities that the panel checks

Build a role report from `Panel::abilities`. It lists every named ability that the panel checks, once for each part of the panel that it guards: the panel itself, a resource or a page. The panel's own come first, then each resource's, then each page's, plugins' included:

| Guards | Abilities |
|---|---|
| The panel | Its access rule, `activity_log_page`, its second factor providers' actions' `authorize`, the `visible_for` of its navigation items, user menu items, render hooks, widgets and assistant, with the assistant's `share_screens_for`, and its own actions' `authorize` |
| A resource | The policy's methods that its pages call, its export, import and reorder, and the optional methods that the policy declares, such as `share_views` and `revoke_ai_access`. Then its record pages' `policy` and own `authorize_submit`, each action's own `authorize`, the abilities that its fields, layouts, columns, entries, widgets, URL actions and relation managers take with an `_for` setter, except a table's `read_only_for`, and its relation managers' export and import, by the names of their records' policy |
| A page | A [schema page](../../panels/pages.md#schema-pages)'s policy method and its own `authorize_submit`, a [custom page](../../panels/pages.md#custom-pages)'s and a dashboard's `authorize`, a custom page's handlers' `authorize`, and its actions' and fields' abilities |

An ability's name is `Owner::method`, declared once, with the ability:

| Ability | Named by | Name |
|---|---|---|
| A resource's policy methods | `policy = ProductPolicy` on the resource | `ProductPolicy::update` |
| A schema or record page's policy | `policy = ReportPolicy::view_revenue` on the page | `ReportPolicy::view_revenue` |
| A page's own `authorize_submit` | The page's type | `SettingsPage::authorize_submit` |
| An action's own `authorize` | Its type, which `#[derive(Action)]` writes as `ActionName::OWNER` | `RefundOrder::authorize` |
| A custom page's, a dashboard's or a page handler's `authorize` | Its `OWNER` constant, such as `const OWNER: &'static str = "ReportsPage";` | `ReportsPage::authorize` |
| A function that `Panel::new` or an `_for` setter takes | `halogen::ability!`, as `ability!(ProductPolicy::view_cost)` | `ProductPolicy::view_cost` |

`ability!` takes the function's path and names it by the path's last two segments, without their generic arguments, so `ability!(policies::view_reports)` is `policies::view_reports`. Here a product's cost shows to the users whom `view_cost` allows, and a role can grant it:

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/named-ability]{meta='title="src/admin/resources/products.rs"'}

A function passed without `ability!`, such as `visible_for(ProductPolicy::view_cost)`, or a closure, runs as written but has no name. The report leaves it out, the hooks never see it, and no role can grant it, so a permissions editor shows only named abilities. A page's `policy` of one segment, such as `policy = can_view_reports`, has no owner and no name, and neither has a custom page, a dashboard or a handler without `OWNER`. The built-in actions, such as `DeleteAction`, ask the resource's policy and add no name of their own.

The owner is an identifier that starts with a letter, and the method is in snake case. One function named in several places, such as `view_cost` on a field and a column, is one ability, listed once for each part that it guards. A relation manager's export is listed the same way: `OrderItemPolicy::export` under the orders resource that holds the manager, and under the order items resource when that resource exports too. The panel refuses to boot over a malformed name, and over two different checks under one name, such as two actions named `Publish` in two modules:

```text
the resource `products` checks the ability `ProductPolicy::viewCost`, which names nothing: the method isn't in snake case. Name an ability `Owner::method`, an identifier and a method in snake case, such as `PostPolicy::view_fee`
```

To share a policy across resources on purpose, name the same type in each resource's `policy =`. Its methods stay one ability for each name, listed under each resource, so a role that holds `ProductPolicy::update` gets it on every one. Two different policy types under one name stop the boot, such as a plugin's `TagPolicy` beside your own, since one role grant would cover both. Rename your own type, which renames its abilities.

`access_report` resolves `Panel<User>` and prints each ability with the label of what it guards:

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/3]{meta='title="src/admin/access.rs"'}

The label is in the user's language: the panel's brand name, a resource's plural label such as "products", or a page's title. A role editor groups abilities by that label. `Panel::allows` answers what the member's role gets of an ability that takes the user alone, as the panel would check it. An ability that takes a record, such as `update`, answers `None`, since the report has no record.

## Answer before the policies

Register `verified_catalog` with `Panel::authorize_with` on the panel that serves products. The hook reads the ability's owner and method, and decides whether the user's email must be verified.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/4]{meta='title="src/admin/mod.rs"'}

An unverified user loses the controls that create, edit and delete products, and their direct requests answer `403`. For every other check the hook returns `None`, which leaves the decision to the next hook or the method itself.

Your hooks and plugins' hooks run in the order they were registered. The first `Some(true)` allows, and the first `Some(false)` denies. Guests skip the hooks. A denial of `ReportsPage::authorize` hides the page and blocks its handlers and header actions too. A request that only reads asks the hooks once about each ability of a user, so a navigation item's `visible_for(ability!(ProductPolicy::create))` and the resource's own `create` get one answer.

The hooks answer every ability that the report lists, and nothing else. Name a check with `ability!` or `OWNER` when a role editor should decide it. The hooks can't widen a tenant's or a resource's query scope, and a record outside the scope stays a `404`.

A check that restricts the user, the second factor's [`required_for`](../users-and-access/mfa.md) and a table's `read_only_for`, is its policy's alone, so no hook or role lifts it, even when `ability!` names its function.

In a panel with tenants, the panel checks its access rule before it identifies the tenant, and a page outside a tenant, such as the one that registers a tenant, has none. `halogen::tenancy::id()` answers `None` there, so a hook that keeps its answers by tenant returns `None` and leaves those checks to their policies. The rest run under a tenant: the pages, the HTTP API and the MCP server's tools, whose panel URL answers `403`.

### Grants that a roles table keeps

A role editor can list `Panel::abilities` and store grants under each ability's `name()`, such as `ProductPolicy::update`. The name is the text that you declared, so it stays the same across releases of Rust and Halogen, and Go gives the same declaration the same name. Resolve the user's roles by the user's key and the model's alias in the hook. A plugin over the Spatie permission schema, for example, reads the assignments from `model_has_roles`.

To put **Assign roles** on the users resource alone, add it in [`Panel::resources_with`](../../resources/pages.md#extend-several-lists), whose closure receives each resource's `ResourceIdentity`. Compare its `model()` with `TypeId::of::<User>()`, or its `slug()` with `"users"`, and add the action to that resource's `ResourceAdditions`.

## Troubleshooting

If staff can list products but can't open one, check whether View falls back to `update`. Add a [separate View ability](../../resources/pages.md#separate-reading-from-editing) for readers. If staff can list too many rows, narrow the [query scope](scoping.md).

If a hook misses a check, look for its name in the access report. A check that the report leaves out, such as a function passed without `ability!`, never reaches the hook.

If the panel refuses to boot over two checks under one name, rename one owner, or name the same function in both places.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Add actions and columns to every resource](../../resources/pages.md#extend-several-lists)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Testing: [Test authorization](../testing/authorization.md)
