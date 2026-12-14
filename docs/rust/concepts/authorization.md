---
title: Policies and record scopes
description: Separate the records a user can reach from the operations they may perform, including fields, actions and bulk requests.
type: explanation
related:
  - resources/authorization
  - resources/scoping
  - forms/field-authorization
  - testing/authorization
prerequisites:
  - concepts/request-lifecycle
---

A staff member can find a delivered order in Shop and read its address. They can't ship it again or delete it. A [query scope](../resources/scoping.md) determines which records the user can find. A [policy](../resources/authorization.md) decides what they can do with each one.

## Panel entry and resource abilities

The [panel access rule](../users-and-access/panel-access.md) admits a user to the panel. The resource then checks the ability for the requested operation.

| Policy method | What it controls |
|---|---|
| `view_any` | List access, search and the resource's navigation item |
| `create` | Opening Create and storing a record |
| `update` | Opening Edit, saving and, by default, viewing a record |
| `view` | Viewing a record independently when the resource sets `view = true` |
| `delete` | Deleting a reachable record |
| `restore`, `force_delete` | Recovering or permanently deleting a trashed record |

Shop's `OrderPolicy` uses `bool` for three decisions that apply to everyone on the team. The other two use Laravel for Rust's `Access` so the panel can explain a refusal.

::include[../../../rust/examples/shop/docs/concepts/src/authorization.rs#concepts/authorization/1]{meta='title="src/models/order.rs"'}

The delete ability checks the user. The shipping ability checks the record. `OrderStatus::is_open` accepts pending and processing orders. An admin can delete an order but still can't ship a delivered one.

Rust checks that the policy implements the methods required by the resource. They can be async or return a `laravel::Result`. The shipping action calls the additional `ship` ability when it authorizes a run.

## Reachable records

Halogen applies tenant ownership before the resource's `query` hook. Both narrow the database query before it fetches rows. That keeps inaccessible orders out of the list and its counts.

A direct record URL starts from the same query. A key outside the scope gives `404` before the record ability runs. The same lookup protects writes and action requests.

A relationship select needs the related resource's scope and authorization. Register that resource in the same panel. The boot check catches a missing registration. When a user saves, the server checks the submitted key again.

If you look up a model directly in an application route, apply the appropriate scope and policy there too. Panel registration doesn't change arbitrary model queries.

## Actions and field access

A bulk action checks each selected order. If a selection contains a pending order and a delivered one, the handler can ship the first and skip the second. [Test both outcomes](../testing/actions.md#run-a-bulk-action) in one request.

[Field abilities](../forms/field-authorization.md) control which values reach the browser and which values a user may change. Here `ContactDetailsPolicy::view_phone` checks the user's role. The `Form<Customer>` builder applies that ability to the phone input.

::include[../../../rust/examples/shop/docs/concepts/src/authorization.rs#concepts/authorization/2]{meta='title="src/admin/resources/customers.rs"'}

Staff receive the name field. Only admins receive the phone field and its value. If staff should see the number but leave it intact, use `editable_for`. In both cases Halogen excludes an unauthorized change from validation and persistence.

Apply an appropriate check anywhere else you display the number. Use display expressions for conditions such as showing a second address when a user selects a delivery option. They describe form behavior. A policy decides who may read the address.

## Denials and repeated checks

A denied `view_any` removes the navigation item and blocks the list. A denied `create` removes the create button. A reachable record can still give `403` on Edit. A policy can also hide it with `Access::deny_as_not_found`.

A refused form submission can return to the form with a danger toast. A direct action request can return the denial status. Check the stored record in both tests.

Permission can change between opening and submitting a form. Halogen repeats the checks on submission, so a button left on an open page can't preserve revoked access.

## Why it works this way

Shop keeps its two roles on the user. The same policy methods can combine those roles with order status without maintaining a separate permission store.

Filament offers bulk abilities such as `deleteAny`. Checking each selected record lets Halogen account for differences within the selection. If an ability queries the database, those reads grow with the selection. Limit the selection size and test a mixture of allowed and refused records.

## See also

- **How-to** [Authorize a resource](../resources/authorization.md)
- **How-to** [Scope records](../resources/scoping.md)
- **Reference** [Policy methods](../users-and-access/policies.md)
- **Testing** [Test authorization](../testing/authorization.md)
