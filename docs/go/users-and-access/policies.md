---
title: Policy methods
description: Look up the abilities that control panel admission, resource operations, pages, actions and account access, with the name of each.
type: reference
related:
  - concepts/authorization
  - resources/authorization
  - forms/field-authorization
  - testing/authorization
  - users-and-access/impersonation
prerequisites:
  - concepts/authorization
filament: Policies
---

Halogen checks an ability when a user requests the operation it protects. A direct request faces the same policy as a request from a visible control. See [policies and record scopes](../concepts/authorization.md) for the order of the checks.

## Policy signatures

Give `Resource.Policy` a `halogen.Policy[M, U]`. A list ability returns `auth.Ability[U]`. A record ability first takes a `*M`, so the returned function can use both the stored record and the signed-in user.

::include[../../../go/examples/shop/docs/users-and-access/policies/admin/orders.go#users-and-access/policies/1]{meta='title="admin/orders.go"'}

An ability returns `nil` to allow the operation. Use `auth.Allow` for a boolean decision or `auth.Deny` to give the user a reason. Return the errors of database calls. The compiler checks signatures, and the panel's registration reports missing required abilities. A request that only reads asks each ability once about a user, and once about a user and a record. A write asks each time, so a policy can count what the user has written.

## Panel and presentation abilities

| Declaration | Arguments | Effect |
|---|---|---|
| `halogen.NewPanel` | User | Refuse credentials at login or answer `403` on a protected request |
| Multi-factor authentication's `RequiredFor` | User | Require setup of the users whom the ability allows |
| `ActivityLogPage` | User | Hide the item and refuse the page on denial |
| `AccountDeletionFor` | User | Show the reason in the profile's section and refuse the deletion on denial |
| Navigation or menu `VisibleFor` | User | Hide the link on denial |
| Render hook `VisibleFor` | User | Omit the content on denial |
| Widget `VisibleFor` | User | Skip the widget and its content on denial |
| Assistant `VisibleFor`, `ShareScreensFor` | User | Close the assistant, or keep the user's screens to themselves, on denial |

The destination still checks access when its link is hidden. Each of these takes a policy function, or one that `ability.New` declares with its name: `VisibleFor(policies.ViewRevenue)`, after `var ViewRevenue = ability.New("ReportPolicy", "view_revenue", ...)`, is the ability `ReportPolicy::view_revenue`. `Panel.Abilities` lists the panel's named abilities, and the resources' and pages' after them. `Panel.AuthorizeFunc` receives the context, a user and the `PolicyAbility` of every check that the list holds before its ability runs. The first hook returning a pointer to `true` or `false` decides. Return `nil` to continue. Guests skip these hooks.

A plain policy function, or a function literal, runs as written but has no name. The list leaves it out, no hook answers it and no role can grant it. A name's owner is an ASCII letter, then ASCII letters, digits and underscores, and its method is in snake case, and the panel refuses to boot over a malformed name or two declarations of one name. [List the abilities that the panel checks](../resources/authorization.md#list-the-abilities-that-the-panel-checks) shows a report and a hook.

## Resource abilities

For orders, user means `*models.User` and record means `*models.Order`. Tenant and resource scopes constrain record lookup first. The panel names each ability by the policy's `Owner`, or else by the model's type name followed by `Policy`, as `OrderPolicy::update`, whatever function decides it.

| Policy field | Record | Purpose and default |
|---|---|---|
| `ViewAny` | No | List, search and related choices. Supply this or `GuestViewAny`. |
| `Create` | No | Required for creation, including creation through a select. |
| `Update` | Yes | Required for editing, saving and editable cells. |
| `Delete` | Yes | Required for deletion, including each record in a bulk delete. |
| `View` | Yes | Read a record. Defaults to `Update`. |
| `Restore`, `ForceDelete` | Yes | Restore a trashed record or delete it permanently. Supply both for soft deletes. |
| `Reorder` | No | Required for a reorderable table. |
| `Export` | No | Additional check after list access. |
| `Import` | No | Defaults to `Create`, or list access for an update-only import. |
| `ShareViews` | No | Share a saved view. Denied by default. |
| `ViewActivity` | Yes | Restrict the activity timeline beyond read access. |
| `Discuss` | Yes | Post to a discussion. Defaults to read access. |
| `ModerateDiscussion` | Yes | Moderate other authors' messages. Denied by default. |
| `RevokeAIAccess` | Yes | On the resource of the panel's users, see and revoke another user's [tokens and AI clients](../../integrations/access.md#revoke-a-token). Denied by default. |

The panel lists an optional ability that the policy sets, and its hooks answer it. Set `Owner` to name the abilities after another type, as `Owner: "ImagePolicy"` does for the policy of a store of `MediaFile` images.

### Related records

A relation manager on Edit requires permission to update the owner. On View it requires read access. The related resource still limits which records the user can list. A manager checks the corresponding permissions for creation, edits, links and deletion. The panel lists the manager's own actions and setters' named abilities under its owner's resource.

## Fields, columns and entries

`VisibleFor` takes a user ability. Denying it removes a field or layout and its values, a column and its search and sort options, or an infolist entry and its value. `EditableFor` keeps a field visible but read-only and excludes it from validation and writes. A URL action's `VisibleFor` hides the action.

These abilities take no record. Pass one that `ability.New` declares, such as `ProductPolicy::view_cost`, for one that a role decides: the panel lists it under the resource or the page whose form, table or infolist holds it, once however many setters take it. Use [field authorization](../forms/field-authorization.md) for write protection even when a display callback hides the field.

## Pages and dashboards

| Declaration | What it protects |
|---|---|
| `halogen.NewPage` access | The schema page and its navigation item |
| Schema page `SubmitFor` | Saving after admission. A denial leaves the form read-only. |
| Record page `VisibleFor`, `SubmitFor` | The resource's read permission controls admission, and `VisibleFor` adds an ability over the record. `SubmitFor` selects a save ability, with `Update` as the default. |
| Custom page `Authorize` | Page data, handlers and header actions |
| Custom page handler `Authorize` | The handler, after page access |
| Dashboard `VisibleFor` | Dashboard access and widget data |

A denied submit leaves the page read-only and skips its handler. Restrict page access separately when the displayed values are sensitive.

The panel lists these checks under these names, which its hooks answer:

| Check | Name |
|---|---|
| A schema page's access, `SubmitFor` and `ModerateDiscussionFor`, a record page's `VisibleFor` and `SubmitFor`, and a dashboard's `VisibleFor` | The name that `ability.New` or `ability.NewRecord` declares, as `ReportPolicy::view_revenue`. A plain function has no name. |
| A schema page's `AccessAbility(name)` | `name`, for its access, in place of what its function declares |
| A custom page's or a handler's `Authorize` | The type's name, as `ReportsPage::authorize` |

A record page without `SubmitFor` asks the resource's `Update`, which the resource lists.

## Actions

`Authorize` receives the context and user. A record action also receives the record, a bulk action checks each selected record, and a form action receives a record pointer that is `nil` on Create. Resource actions, page actions and user menu actions have no record.

The panel lists an action's own `Authorize` by its type's name, without type arguments, as `MarkAsShipped::authorize`, and its hooks answer it first. A built-in action that asks the resource's policy, such as `NewDeleteAction`, adds no ability of its own. Check business rules in the action. For example, Shop's shipping action calls `policies.ShipOrder(order)(ctx, user)`. The run checks authorization again even when the list showed the action.

## Discussions

Readers can see the thread and appear as mention candidates. On a resource with `Discussions()`, the example lets the team post while an order is open. Authors may edit and delete their own messages. `ModerateDiscussion` governs changes to someone else's messages.

Schema pages use page admission for reading and posting. Use `ModerateDiscussionFor` to grant moderation.

## Impersonation

The actor must pass `CanImpersonate`. By default another impersonator is protected as a target. Implement `CanBeImpersonated` to choose eligible targets. The target must also pass panel admission. See [impersonation](impersonation.md).

## Guests

In a panel with `GuestAccess()`, supply `GuestViewAny` and `GuestView` for public reads. These return Laravel Go's `auth.GuestAbility[U]`. Handle a `nil` user in guest-aware callbacks. Member write abilities still require authentication.

## See also

- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Decide who may use a panel](panel-access.md)
- How-to: [Customize the user menu](../../panels/navigation.md#user-menu)
- Testing: [Test authorization](../testing/authorization.md)
