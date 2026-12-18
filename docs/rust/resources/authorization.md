---
title: Authorize a resource
description: Authorize resource operations with policies, list every ability the panel checks, answer them ahead of the policies, and handle denials.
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

Let staff browse the catalog while only admins change it. A [policy](../concepts/authorization.md) decides which operations a user can perform. A [query scope](scoping.md) decides which rows they can reach.

## Declare operation abilities

Set `policy = ProductPolicy` on the [resource](definition.md). This policy allows everyone on the panel to list products. The other three methods call `keeps_catalog`, so staff get the same reason for each refusal.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/1]{meta='title="src/models/product.rs"'}

An ability returns `bool`, `Access` or a `laravel::Result` wrapping either, and runs synchronously or asynchronously. Use `Access::deny` for a specific message. A missing required method fails to compile.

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

Halogen leaves out the controls of denied operations. A direct visit to a denied page answers `403`. A refused write keeps the input and shows the reason. A record outside the query scope answers `404`, even when the policy would allow it.

## Add user-dependent validation

Use `rules` when a user may edit an order but can't choose every status. Here staff get a field error when they submit `Cancelled`, and admins get no extra rule.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/2]{meta='title="src/admin/resources/orders.rs"'}

`rules` takes the user and the stored order, which is `None` on Create. Its `Rules<Order>` add to the select's required rule. The boot refuses a rule for a field that the form lacks. Use `Hidden::fill_on_create` for a value that the server supplies.

## Cover related operation paths

Fields check `visible_for` and `editable_for`, as [field authorization](../forms/field-authorization.md) shows. `Table::read_only_for` removes selection and actions for the users it matches, and refuses their action requests. [A form lock](edit-page.md#lock-a-records-form) stops saves with a reason.

A custom action checks its own `authorize`, and a [record page](record-pages.md) its own `policy` when it names one. A relationship select that creates a record uses the related resource's policy, validation and write hooks. Test each route with a user who lacks access.

## List the abilities that the panel checks

Build a role report from `Panel::abilities`. It lists every ability that the panel checks, once each, with what it guards: the panel itself, a resource or a page. The panel's own come first, then each resource's, then each page's, plugins' included:

| Guards | Abilities |
|---|---|
| The panel | Its access rule, `activity_log_page`, the second factor's `required_for`, and the `visible_for` of its navigation items, user menu items, render hooks, widgets and assistant, with the assistant's `share_screens_for`, and its own actions' `authorize` |
| A resource | The policy's methods that its pages call, its export, import and reorder, and the optional methods that the policy declares, such as `share_views` and `revoke_ai_access`. Then its record pages' `policy` and own `authorize_submit`, each action's own `authorize`, and the abilities that its fields, layouts, columns, entries, widgets, URL actions and relation managers take with an `_for` setter |
| A page | A [schema page](../pages/schema-pages.md)'s policy method and its own `authorize_submit`, a [custom page](../pages/custom-pages.md)'s and a dashboard's `authorize`, a custom page's handlers' `authorize`, and its actions' and fields' abilities |

Each ability is named `Owner::method`: the type whose method decides it, such as the policy `ProductPolicy` or the action `RefundOrder`, or the module of a free function, such as `policies::view_reports`. The method keeps its name, so `ProductPolicy::update` and `RefundOrder::authorize` are two abilities. The built-in actions, such as `DeleteAction`, ask the resource's policy and add no name of their own.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/3]{meta='title="src/admin/access.rs"'}

`access_report` resolves `Panel<User>` and prints each ability with the label of what it guards, in the user's language: the panel's brand name, a resource's plural label such as "products", or a page's title. A role editor groups abilities by that label. `Panel::allows` answers what the member's role gets of an ability that takes the user alone, as the panel would check it. An ability that takes a record, such as `update`, answers `None`, since the report has no record.

Give policies, actions and pages distinct type names, across modules too, since two owners of one name share their abilities' names.

## Answer before the policies

Register `verified_catalog` with `Panel::authorize_with` on the panel that serves products. The hook reads the ability's owner and method, and decides whether the user's email must be verified.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/4]{meta='title="src/admin/mod.rs"'}

An unverified user loses the controls that create, edit and delete products, and their direct requests answer `403`. For every other check the hook returns `None`, which leaves the decision to the next hook or the method itself.

Your hooks and plugins' hooks run in the order they were registered. The first `Some(true)` allows, and the first `Some(false)` denies. Guests skip the hooks. A denial of `ReportsPage::authorize` hides the page and blocks its handlers and header actions too. A request that only reads asks the hooks once about each ability of a user, so a navigation item's `visible_for(ProductPolicy::create)` and the resource's own `create` get one answer.

The hooks answer every ability that the report lists, and nothing else. An ability given as a closure, such as `visible_for(|user: &User| user.is_admin())`, has no name that a role could hold: it runs as written, without the hooks, and the report leaves it out. Pass a named method when a role editor should decide it. The hooks can't widen a tenant's or a resource's query scope, and a record outside the scope stays a `404`.

### Grants that a roles table keeps

A role editor can list `Panel::abilities` and store grants under each ability's `name()`, such as `ProductPolicy::update`. Resolve the user's roles by the user's key and the model's alias in the hook. A plugin over the Spatie permission schema, for example, reads the assignments from `model_has_roles`.

To put **Assign roles** on the users resource alone, add it in [`Panel::resources_with`](list-page.md#add-actions-and-columns-to-every-resource), whose closure receives each resource's `ResourceIdentity`. Compare its `model()` with `TypeId::of::<User>()`, or its `slug()` with `"users"`, and add the action to that resource's `ResourceAdditions`.

## Troubleshooting

If staff can list products but can't open one, check whether View falls back to `update`. Add a [separate View ability](view-page.md#separate-reading-from-editing) for readers. If staff can list too many rows, narrow the [query scope](scoping.md).

If a hook misses a check, compare its name with the access report. A check that the report leaves out, such as a closure's, never reaches the hook.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Add actions and columns to every resource](list-page.md#add-actions-and-columns-to-every-resource)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Testing: [Test authorization](../testing/authorization.md)
