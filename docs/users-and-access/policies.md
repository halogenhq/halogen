---
title: Policies
description: Find the ability that controls each resource operation, page, action and part of the panel.
type: reference
related:
  - users-and-access/authorization
  - users-and-access
  - test-and-deploy/test-resources
---

A policy groups the decisions Halogen asks about a user and, for a record operation, the record.

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/orders.go#users-and-access/policies/1]{meta='title="admin/orders.go"'}

## Resource abilities

Use these checks for a model resource. The list check can also be [guest-aware](authorization.md#guest-access). Edit, delete, View, recovery, timeline, discussion, moderation and client access check a specific record.

| Option | Rust | Go | Does |
|---|---|---|---|
| List | `view_any` | `ViewAny` | Required for lists, search, bulk runs and related choices. |
| Create | `create` | `Create` | Required for creation, including through a select. |
| Edit | `update` | `Update` | Required for edits and editable cells. |
| Delete | `delete` | `Delete` | Required for each deletion, including bulk selections. |
| View | `view` | `View` | Opens a record. Defaults to edit access. |
| Recovery | `restore`, `force_delete` | `Restore`, `ForceDelete` | Both required for soft deletes. |
| Ordering | `reorder` | `Reorder` | Required for a reorderable table. |
| Export | `export` | `Export` | Adds a check after list access. |
| Import | `import` | `Import` | Defaults to create access, or list access for update-only imports. |
| Saved views | `share_views` | `ShareViews` | Allows sharing. Defaults to denial. |
| Timeline | `view_activity` | `ViewActivity` | Restricts activity history beyond read access. |
| Discussion | `discuss` | `Discuss` | Allows posts and replies. Defaults to read access. |
| Moderation | `moderate_discussion` | `ModerateDiscussion` | Manages others' messages. Defaults to denial. |
| Client access | `revoke_ai_access` | `RevokeAIAccess` | Shows and revokes another user's tokens and connected clients. Defaults to denial. |

## Pages and actions

:::rust
A schema page requires a `policy`. Its `authorize_submit` allows saving by default. On a record page, the defaults are resource read and update access respectively. Use `moderate_discussion` for a schema page's moderators.

A custom page, its handlers and a dashboard use `authorize`. A handler runs after page access.
:::

:::go
`halogen.NewPage` takes the page's access check. Use `SubmitFor` to restrict saving and `ModerateDiscussionFor` to choose moderators. On a record page, `VisibleFor` adds to read access and `SubmitFor` defaults to update access.

Dashboards use `VisibleFor`. Custom pages and their handlers use `Authorize`. The handler checks access after the page does.
:::

An action's :rust[`authorize`]:go[`Authorize`] checks the user and each target record. Form actions have no record on Create. Page, resource and panel actions need no record.

:::rust
Use `Action` for a record and `BulkAction` or `BulkCollectionAction` for a selection. `FormAction`, `ResourceAction`, `PageAction` and `PanelAction` cover the other contexts. For panel-wide resource additions, use `PanelRecordAction`, `PanelBulkAction` or `PanelResourceAction`.
:::

## Panel content

:rust[`visible_for`]:go[`VisibleFor`] controls [fields](authorization.md#field-authorization), columns, entries, URL actions, navigation and menu items, render hooks, widgets and the assistant. :rust[`share_screens_for`]:go[`ShareScreensFor`] controls screen sharing separately. :rust[`activity_log_page`]:go[`ActivityLogPage`] gates the panel's activity log.
