---
title: Authorize a resource
description: Authorize resource operations with policies, list the abilities the panel checks, answer them ahead of the policies, and handle denials.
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

Set `policy = ProductPolicy` on the [resource](definition.md). This policy allows everyone on the panel to list products. The other three methods call `keeps_catalog` so staff get the same reason for each refusal.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/1]{meta='title="src/models/product.rs"'}

An ability can return `bool`, `Access` or a `laravel::Result` wrapping either. It can run synchronously or asynchronously. Use `Access::deny` for a specific message. A missing required method fails compilation.

## Match abilities to requests

| Method | Where Halogen checks it |
|---|---|
| `view_any(user)` | Navigation, List and its requests |
| `create(user)` | Opening and submitting Create, including modals |
| `update(user, record)` | Opening and submitting Edit, plus View for a policy without `view` |
| `view(user, record)` | View, when the policy has it |
| `delete(user, record)` | Single deletion and each bulk deletion |
| `restore`, `force_delete` | Recovery and permanent deletion |
| `export(user)` | Optional export check after `view_any` |
| `import(user)` | Import access. Defaults to `create`, or `view_any` for updates alone. |

Halogen omits controls for denied operations. A direct visit to a denied page returns `403`. A refused write preserves input and displays the reason. An out-of-scope record returns `404`, even if the policy would allow access.

## Add user-dependent validation

Use `rules` when a user may edit an order but can't choose every status. Here staff get a field error if they submit `Cancelled`. Admins get no extra rule.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/2]{meta='title="src/admin/resources/orders.rs"'}

`rules` takes the user and an optional stored order, which is `None` on Create. Its `Rules<Order>` supplement the select's required rule. Boot rejects a rule for a missing form field. Use `Hidden::fill_on_create` for a server-supplied value.

## Cover related operation paths

Fields can check `visible_for` and `editable_for`. Use `Table::read_only_for` to remove selection and actions for matching users and refuse their action requests. Use [a form lock](edit-page.md#lock-a-records-form) to stop saves with a reason.

Custom actions check their own authorization. A relationship select that creates a record uses the related resource's policy, validation and write hooks. Test each route with a user who lacks access.

## List the abilities that the panel checks

Build a role report with `Panel::abilities`. The list includes plugin contributions and reflects each resource's configuration, including the policy's own `view`, trash, import and export abilities. A [schema page](../pages/schema-pages.md) contributes its declared policy method. A [custom page](../pages/custom-pages.md) contributes its type's `authorize`.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/3]{meta='title="src/admin/access.rs"'}

`access_report` resolves `Panel<User>` and reads the resource or page slug from `AbilitySubject`. Each line gives the slug, policy and method, then the result of `Panel::allows`. A record-dependent ability such as `update` returns `None` because the report supplies no record.

The panel identifies a policy by the last segment of its path. Give policies and custom page types distinct names even across modules.

## Answer before the policies

Register `verified_catalog` with `Panel::authorize_with` on the panel that serves products. The hook checks the policy name and method before deciding whether the user's email must be verified.

::include[../../../rust/examples/shop/docs/resources/src/authorization.rs#resources/authorization/4]{meta='title="src/admin/mod.rs"'}

An unverified user loses the product creation, editing and deletion controls. Direct requests fail with `403`. For every other check the hook returns `None`, leaving the decision to the next hook or the policy.

Your hooks and plugin hooks run in registration order. The first `Some(true)` allows or `Some(false)` denies. Guests skip the hooks. A denial of `ReportsPage::authorize` hides the page and blocks its handlers and header actions too.

These hooks cover the listed abilities. They can't expand a tenant or resource scope. Custom actions, record page policies, field abilities, discussions, shared saved views, activity and AI access retain their own checks.

### Grants that a roles table keeps

A role editor can list `Panel::abilities` and store grants under names such as `ProductPolicy::update`. Resolve roles by user key and model alias in the hook. For example, a plugin using the Spatie permission schema can read assignments from `model_has_roles`.

To put **Assign roles** on the users resource, match `ResourceIdentity::model` inside [`Panel::resources_with`](list-page.md#add-actions-and-columns-to-every-resource).

## Troubleshooting

If staff can list products but can't open one, check whether View uses `update`. Add a [separate View ability](view-page.md#separate-reading-from-editing) for readers. If staff can list too many rows, narrow the query.

If a hook misses a check, compare both names against the access report. A check outside the report never reaches the hook.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Add actions and columns to every resource](list-page.md#add-actions-and-columns-to-every-resource)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Testing: [Test authorization](../testing/authorization.md)
