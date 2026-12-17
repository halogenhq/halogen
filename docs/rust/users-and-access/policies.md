---
title: "Policy methods"
description: Look up the authorization abilities used by panels, resources, fields, pages, actions and account features.
type: reference
related:
  - concepts/authorization
  - resources/authorization
  - forms/field-authorization
  - users-and-access/guest-access
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: Policies
---

Halogen checks an ability when a user requests the operation it protects. A direct request faces the same policy as a request from a visible control.

## Policy signatures

Import `policy` and `Access` from `laravel::auth`. In `OrderPolicy`, listing and creation take `&User`. Updating, deleting and shipping also take the stored `&Order`.

::include[../../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/1]{meta='title="src/models/order.rs"'}

This policy allows the team to list, create and update orders. Only admins can delete. The application-specific `ship` method allows pending and processing orders. Call it explicitly from an action or field rule.

Methods can be synchronous or async and return `bool`, `Access` or a `laravel::Result` of either. Use `Access` to explain a denial. Rust checks required methods at compilation. A request that only reads asks each method once about a user, and once about a user and a record. A write asks each time, so a policy can count what the user has written. [Policies and record scopes](../concepts/authorization.md) explains how lookup limits the records a policy sees.

## Panel and presentation abilities

| Registration | Arguments | Effect |
|---|---|---|
| `Panel::new` | User | Refuse credentials at login or return `403` on a protected request |
| MFA `required_for` | User | Require enrollment on approval |
| `activity_log_page` | User | Hide the item and refuse the page on denial |
| Navigation or menu `visible_for` | User | Hide the link on denial |
| Render hook `visible_for` | User | Omit the content on denial |
| Widget `visible_for` | User | Skip the widget and its content on denial |

The destination still checks access when its link is hidden. `Panel::authorize_with` receives a user and `PolicyAbility` before the resource and page checks listed by `AnyPanel::abilities`. The first hook returning `Some(true)` or `Some(false)` decides. Return `None` to continue. Guests skip these hooks. An action's own `authorize` and abilities passed to `_for` setters run independently.

## Resource abilities

For Orders, user means `&User` and record means `&Order`. Tenant and resource scopes constrain record lookup first.

| Ability | Arguments | Requirement or default | Where it runs |
|---|---|---|---|
| `view_any` | User | Required | Lists, searches, filters, tabs and related lookups |
| `create` | User | Required | Create, store and related option creation |
| `update` | User, record | Required | Edit, update, editable cells and association changes |
| `delete` | User, record | Required | Single and bulk deletion |
| `view` | User, record | Optional: without it, reads use `update` | View and related pages |
| `restore` | User, record | Required for soft deletes | Restore and undo deletion |
| `force_delete` | User, record | Required for soft deletes | Permanent deletion |
| `reorder` | User | Required for reorderable tables | Drag controls and writes |
| `export` | User | Allowed after list access | Export requests, jobs and downloads |
| `import` | User | Create access, or list access for update-only imports | Import workflow |
| `share_views` | User | Denied | Share saved views |
| `view_activity` | User, record | Record read access | Activity history |
| `discuss` | User, record | Record read access | Posts and replies |
| `moderate_discussion` | User, record | Denied | Manage other authors' messages |
| `revoke_ai_access` | User, record | Denied | Revoke another user's clients or tokens |

Write policies see stored values. Apply restrictions on submitted values through validation and field authorization. Import and export checks repeat for queued work and downloads. [Client grants](../integrations/access.md#how-a-grant-meets-the-policies) further limit delegated access.

### Related records

A relation manager needs owner update access on Edit and read access on View. The related resource applies its own scope and `view_any` to the rows. Its policy checks `create` for additions, `update` for edits and association changes, and `delete` for removals.

## Fields, columns and entries

| Setter | Arguments | On denial |
|---|---|---|
| Field or layout `visible_for` | User | Omit components and values and reject submitted values |
| Field `editable_for` | User | Show a read-only field and skip validation and writing |
| Column `visible_for` | User | Omit values and disable searching, sorting and filtering by the column |
| Entry `visible_for` | User | Omit the entry and its value |

These abilities take no record. Use [field authorization](../forms/field-authorization.md) for write protection even when a display callback hides the field.

## Pages and dashboards

| Check | Arguments | Requirement or default |
|---|---|---|
| Schema page `policy` | User | Required. Denial hides the item and returns `403` |
| Record page `policy` | User, record | Resource read access |
| Schema page `authorize_submit` | User | Allowed after page access |
| Record page `authorize_submit` | User, record | Resource update access |
| Custom page `authorize` | User | Required for props, handlers and header actions |
| Dashboard `authorize` | User | Allowed for the page and deferred content |

A denied submit leaves the page read-only and skips its handler. Restrict page access separately when the displayed values are sensitive.

## Actions

| Trait | Arguments to `authorize` |
|---|---|
| `Action<R>` | User and record |
| `BulkAction<R>`, `BulkCollectionAction<R>` | User and each selected record |
| `ResourceAction<R>`, `PageAction<P>`, `PanelAction<U>` | User |
| `FormAction<M>` | User and optional record, absent on Create |

Each trait above requires authorization. Execution checks scoped records again. Bulk actions handle denied records according to their contract.

For actions added through `Panel::resources_with`, `PanelRecordAction` and `PanelBulkAction` default to the resource's `update` ability. `PanelResourceAction` defaults to `view_any` and can also check the user and resource identity.

## Discussions

Context read access governs discussion reads and mention candidates. On records, `discuss` defaults to read access. On schema pages, admission allows reading and posting. Authors can edit or delete their own messages. Changing someone else's message requires moderation, denied by default.

## Impersonation

The user model supplies `HasImpersonation::can_impersonate` for the actor and `can_be_impersonated` for the target. Starting a session also checks the target's panel admission.

## Guests

With [guest access](guest-access.md), methods taking `Option<&User>` receive `None`. Methods requiring `&User` deny guests without running. This applies to read policies, query, filter, search, tab and ternary hooks, and visibility rules on columns, entries and links.

## See also

- **How-to** [Authorize resources](../resources/authorization.md)
- **How-to** [Control field access](../forms/field-authorization.md)
- **How-to** [Open pages to guests](guest-access.md)
- **Testing** [Test authorization](../testing/authorization.md)
