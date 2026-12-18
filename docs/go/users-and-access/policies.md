---
title: Policy methods
description: Find the abilities that control panel admission, resource operations, discussions and account access.
type: reference
related:
  - concepts/authorization
  - forms/field-authorization
  - testing/authorization
  - users-and-access/impersonation
prerequisites:
  - concepts/authorization
filament: Policies
---

Halogen checks an ability when a user requests the operation it protects. A hidden button alone cannot protect a write. See [policies and record scopes](../concepts/authorization.md) for the order of the checks.

## Policy signatures

Give `Resource.Policy` a `halogen.Policy[M, U]`. A list ability returns `auth.Ability[U]`. A record ability first takes a `*M`, so the returned function can use both the stored record and the signed-in user.

::include[../../../go/examples/shop/docs/users-and-access/policies/admin/orders.go#users-and-access/policies/1]{meta='title="admin/orders.go"'}

An ability returns nil to allow the operation. Use `auth.Allow` for a boolean decision or `auth.Deny` to give the user a reason. Propagate errors from database calls. The compiler checks signatures and panel registration reports missing required abilities. A request that only reads asks each ability once about a user, and once about a user and a record. A write asks each time, so a policy can count what the user has written.

The panel [lists each ability on this page and lets a hook answer it first](../resources/authorization.md#answer-before-the-policies): a resource's policy under the name of its policy's type, or else its model's, such as `OrderPolicy::delete`, and any other under the name of the function or the method that you pass. An ability outside a `Policy` that you write as a function literal has no name, and runs as written.

## Panel and presentation abilities

| Declaration | Decision |
|---|---|
| `halogen.NewPanel` | Admit the user at login and on protected requests |
| Multi-factor authentication's `RequiredFor` | Require setup of the users whom the ability allows |
| `ActivityLogPage` | Show the activity link and allow the page |
| Navigation and menu `VisibleFor` | Include the item |
| Render hook or widget visibility | Include the content for this user |

Protect each destination with its own rule. A link's visibility only changes the menu.

## Resource abilities

For orders, the record argument is a `*models.Order`. The resource finds it within the request's scope before checking the ability. Use field rules for decisions about submitted values.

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
| `RevokeAIAccess` | Yes | On the resource of the panel's users, see and revoke another user's [tokens and AI clients](../integrations/access.md#revoke-a-token). Denied by default. |

### Related records

A relation manager on Edit requires permission to update the owner. On View it requires read access. The related resource still limits which records the user can list. A manager checks the corresponding permissions for creation, edits, links and deletion.

## Fields, columns and entries

`VisibleFor` takes a user ability. Denying it removes a field or layout and its values, a column and its search and sort options, or an infolist entry and its value. `EditableFor` keeps a field visible but read-only and excludes it from validation and writes. See [field authorization](../forms/field-authorization.md).

## Pages and dashboards

| Declaration | What it protects |
|---|---|
| `halogen.NewPage` access function | The schema page and its navigation item |
| Schema page `SubmitFor` | Saving after admission. A denial leaves the form read-only. |
| Record page | The resource's read permission controls admission, and `VisibleFor` adds an ability over the record. `SubmitFor` selects a save ability, with `Update` as the default. |
| Custom page `Authorize` | Page data, handlers and header actions |
| Dashboard `VisibleFor` | Dashboard access and widget data |

Choose page access separately from submit access. A user who cannot submit can still read the values on the page.

## Actions

`Authorize` receives the context and user. A record action also receives the record, a bulk action checks each selected record, and a form action receives a record pointer that can be nil on Create. Resource actions, page actions and user menu actions have no record.

Check business rules in the action. For example, Shop's shipping action calls `policies.ShipOrder(order)(ctx, user)`. The run checks authorization again even when the list showed the action.

## Discussions

Readers can see the thread and appear as mention candidates. On a resource with `Discussions()`, the example lets the team post while an order is open. Authors may edit and delete their own messages. `ModerateDiscussion` governs changes to someone else's messages.

Schema pages use page admission for reading and posting. Use `ModerateDiscussionFor` to grant moderation.

## Impersonation

The actor must pass `CanImpersonate`. By default another impersonator is protected as a target. Implement `CanBeImpersonated` to choose eligible targets. The target must also pass panel admission. See [impersonation](impersonation.md).

## Guests

In a panel with `GuestAccess()`, supply `GuestViewAny` and `GuestView` for public reads. These return Laravel's `auth.GuestAbility[U]`. Handle a nil user in guest-aware callbacks. Member write abilities still require authentication.

## See also

- How-to: [Decide who may use a panel](panel-access.md)
- How-to: [Customize the user menu](../panels/user-menu.md)
- Testing: [Test authorization](../testing/authorization.md)
