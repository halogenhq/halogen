---
title: Policies and record scopes
description: See how Halogen limits the records a user can reach and checks each operation, down to individual form fields.
type: explanation
related:
  - users-and-access/panel-access
  - forms/field-authorization
  - actions/write-an-action
  - testing/resources
prerequisites:
  - concepts/request-lifecycle
---

A member of Shop's staff can open an order and change its shipping address. Only an admin can delete it. The resource's scope determines which orders the team can find. Its policy decides what each person can do with an order they find.

## Panel entry and resource abilities

The [panel's access ability](../users-and-access/panel-access.md) admits a user. Each resource then checks its own `halogen.Policy`. For a panel that requires sign-in, the checks are as follows.

| Ability | What it allows |
|---|---|
| `ViewAny` | Open the list, see its navigation item and search the resource. |
| `Create` | Open the create page and store a record. |
| `View` | Read a record. Halogen uses `Update` if you omit `View`. |
| `Update` | Edit a record and save changes. |
| `Delete` | Delete a record, moving it to the trash if the resource uses `SoftDeletes`. |
| `Restore`, `ForceDelete` | Recover a deleted record or erase it permanently. |

Pass this policy to the orders resource with `Policy(OrderPolicy())`. The abilities in `shop/policies` let both roles list, create and update orders. The delete ability returns a reason for refusing a staff member.

::include[../../../go/examples/shop/docs/concepts/authorization/admin/orders.go#concepts/authorization/1]{meta='title="admin/orders.go"'}

An `auth.Ability[models.User]` receives the request context and the user. It returns `nil` to allow the operation. A record ability such as `Delete` also has the order available when it builds that function.

Registration checks the required abilities. For example, leaving out `Delete` prevents the panel from starting.

```text
halogen: the admin panel's orders resource: its policy leaves out Delete: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in
```

A resource with a trash also needs both recovery abilities. To inspect every check that a panel makes, its own, its resources' and its pages', use `panel.Abilities(ctx)`, which names each one as the [grant hook](../resources/authorization.md#answer-before-the-policies) receives it. The policy's abilities take the name of the policy's owner, as `OrderPolicy::delete`. For a check that needs no record, `panel.Allows(ctx, user, ability)` returns the decision and an error. A `nil` decision means the check needs a record or the panel doesn't recognize it.

## Reachable records

Halogen applies tenant ownership and then the resource's `QueryFunc` to narrow the query. A direct request for an order outside that scope fails at lookup, before the policy can reveal anything about the order. The same boundary applies when a user submits an edit or runs an action.

A relationship select draws its choices from the related resource. Register that resource in the same panel so Halogen can check its list ability and scope. The server checks the submitted key too.

Inside a panel request, `ScopedQuery(ctx)` gives you the resource's scoped query for work such as a badge count. A query you start with `model.Query` in an application route has only the constraints you apply. Check the relevant ability there too.

## Actions and field access

An [action](../actions/write-an-action.md) checks its own `Authorize` method. Shop's shipping action calls `policies.ShipOrder` for each selected order. A pending order can ship while a delivered order in the same selection stays as it is.

[Field abilities](../forms/field-authorization.md) control the data that reaches the form and what the server accepts back. Here `ContactDetailsPolicy::view_phone`, which `ability.New` declares, checks the user's role, and only admins receive the phone field and its value:

::include[../../../go/examples/shop/docs/concepts/authorization/admin/customers.go#concepts/authorization/2]{meta='title="admin/customers.go"'}

Pass `ContactForm` to the resource's `Form` method. If staff should see the number but leave it unchanged, use `EditableFor` in place of `VisibleFor`. In either case, the server excludes a phone value submitted by staff from validation and persistence. Apply the appropriate ability separately wherever else you display the number, including the View page.

An action's `Authorize` and a declared field ability are checks of the panel like its policies: the panel lists them, and a hook that a roles plugin adds answers them first. The action goes by its type, as `MarkAsShipped::authorize`, and the phone field by the name that its ability declares. A plain policy function or a function literal has no name, and only its own code decides it.

## Denials and repeated checks

A denied `ViewAny` removes the navigation item and refuses the list. A denied `Create` removes the create button. A page request for a record outside the scope returns `404`. For a reachable record, `auth.Deny` gives a `403` and `auth.DenyAsNotFound` gives a `404`.

A refused form save can take the user back to the form with a danger toast. A direct action request can return the denial status. Check the stored record in both cases. Halogen repeats authorization on submission, so a user who loses access while a form is open can't save with the earlier permission.

## Why it works this way

Scoping the query keeps inaccessible records out of the results before pagination. A policy can then use the state of each reachable record. Shop can show the whole order history while allowing shipment only for orders that are pending or processing.

That decision costs one check per selected order. If an ability reads the database, account for those reads when choosing how many records to process together. Test a selection containing both eligible and ineligible orders.

An ability's name is the text that you declare, never one that Go derives from a function, since Go gives a function value no stable name. The same declaration has the same name in the Rust edition, so a role's grants carry across both.

## See also

- **How-to** [Control who sees and changes a field](../forms/field-authorization.md)
- **Explanation** [The life of a write](writes.md)
- **Testing** [Test resource pages and writes](../testing/resources.md)
