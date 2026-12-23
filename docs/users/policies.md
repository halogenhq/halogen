---
title: Policies
description: See every question that a policy may answer, and what Halogen does when you leave one out.
type: reference
related:
  - users/authorization
  - users/index
  - resources/deleting-records
  - testing/resources
---

## Introduction

A policy holds your answers to what a user may do with one kind of record. Each question is called an ability. A resource with a model always needs four of them:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/orders.go#users-and-access/policies/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/app/Policies/OrderPolicy.php#users-and-access/policies/1]{meta='title="app/Policies/OrderPolicy.php"'}

This page goes through every ability that Halogen knows. If you haven't written a policy before, start with the [authorization page](authorization.md). It also explains how to give a reason and how to limit the records.

## Abilities of a resource [#resource-abilities]

### Listing, creating, editing and deleting

- :rust[`view_any`]:go[`ViewAny`]:php[`viewAny`] opens the list. It also decides whether the resource appears in the sidebar:rust[, in the search, and in the selects of other forms.]:go[, in the search, and in the selects of other forms.]:php[ and in the selects of other forms.] A bulk action needs it too.
- :rust[`create`]:go[`Create`]:php[`create`] adds a record, also from the form of a select.
- :rust[`update`]:go[`Update`]:php[`update`]:rust[ changes a record, also from an editable column of the table.]:go[ changes a record, also from an editable column of the table.]:php[ changes a record.]
- :rust[`delete`]:go[`Delete`]:php[`delete`] deletes a record. When a user deletes several, Halogen asks about each one.

If you forget one of them, :rust[your application doesn't compile]:go[the panel fails to boot]:php[the panel's test fails, and Laravel refuses the operation]. This way, no operation stays open by accident.

:::rust
A resource that [reads from another service](../resources/custom-data-sources.md) only needs `view_any`, and the ones for what its store can do.
:::

:::go
A resource that [reads from another service](../resources/custom-data-sources.md) only needs `ViewAny`, and the ones for what its store can do. In a panel for guests, `GuestViewAny` may take the place of `ViewAny`.
:::

:::php
A resource that [reads from another service](../resources/custom-data-sources.md) only needs `viewAny`, `view` and the ones for what its store can change.
:::

### Reading a record, its history and the trash

:rust[The other abilities are optional, and you add them when you need them. In this example, the staff can't open an archived product, and nobody may delete a product for good:]:go[The other abilities are optional, and you add them when you need them. In this example, the staff can't open an archived product, and nobody may delete a product for good:]:php[The other abilities are optional, and you add them when you need them. In this example, the staff can't open an archived product:]

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/records]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/products.go#users-and-access/policies/records]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Policies/ViewsProduct.php#users-and-access/policies/records]{meta='title="app/Policies/ProductPolicy.php"'}

:::rust
- `view` opens a record to read it. Without it, the users who may edit a record may also read it.
- `replicate` limits which records may be [copied](../actions/built-in-actions.md#copying-a-record). A copy always needs `view` and `create` too. Without it, those two decide.
- `view_activity` shows the record's [history](../resources/activity-log.md). Without it, everyone who may read the record sees it.
- `restore` and `force_delete` take a record out of the trash, or remove it for good. You need both if your model uses [soft deletes](../resources/deleting-records.md).
:::

:::go
- `View` opens a record to read it. Without it, the users who may edit a record may also read it.
- `Replicate` limits which records may be [copied](../actions/built-in-actions.md#copying-a-record). A copy always needs `View` and `Create` too. Without it, those two decide.
- `ViewActivity` shows the record's [history](../resources/activity-log.md). Without it, everyone who may read the record sees it.
- `Restore` and `ForceDelete` take a record out of the trash, or remove it for good. You need both if your model uses [soft deletes](../resources/deleting-records.md).
:::

:::php
- `view` opens a record to read it. Without it, the users who may edit a record may also read it.
- `restore` and `forceDelete` take a record out of the trash, or remove it for good. You need them if your resource offers the actions that [restore records](../resources/deleting-records.md) or delete them for good.
:::

### Working with the whole list

These abilities are about the list, so they don't receive a record:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/lists]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/categories.go#users-and-access/policies/lists]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Policies/CategoryPolicy.php#users-and-access/policies/lists]{meta='title="app/Policies/CategoryPolicy.php"'}

:::rust
- `reorder` lets a user [drag the rows](../tables/reordering.md) into another order. You need it if the table is reorderable.
- `export` downloads the list as a [file](../resources/exporting.md). Without it, everyone who may see the list may export it. A user who can't see the list can't export it either way.
- `import` adds records from a [file](../resources/importing.md). Without it, the users who may create a record may import. If the import only updates records, the users who may see the list may run it.
- `share_views` shares a [saved view](../tables/tabs-and-saved-views.md) with the team. Without it, nobody may share one.
:::

:::go
- `Reorder` lets a user [drag the rows](../tables/reordering.md) into another order. You need it if the table is reorderable.
- `Export` downloads the list as a [file](../resources/exporting.md). Without it, everyone who may see the list may export it. A user who can't see the list can't export it either way.
- `Import` adds records from a [file](../resources/importing.md). Without it, the users who may create a record may import. If the import only updates records, the users who may see the list may run it.
- `ShareViews` shares a [saved view](../tables/tabs-and-saved-views.md) with the team. Without it, nobody may share one.
:::

:::php
- `export` downloads the list as a [file](../resources/exporting.md). Without it, everyone who may see the list may export it. A user who can't see the list can't export it either way.
- `import` adds records from a [file](../resources/importing.md). Without it, the users who may create a record may import. If the import only updates records, the users who may see the list may run it.
:::

Importing also asks :rust[`create`]:go[`Create`]:php[`create`] or :rust[`update`]:go[`Update`]:php[`update`] for each row of the file.

### Discussing a record

If your team may [discuss a record](../panels/collaboration.md), you may choose who writes, and who looks after the messages:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/discussions]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/discussions.go#users-and-access/policies/discussions]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#users-and-access/policies/discussions]{meta='title="app/Policies/OrderPolicy.php"'}

- :rust[`discuss`]:go[`Discuss`]:php[`discuss`] posts a message or a reply. Without it, everyone who may read the record may write.
- :rust[`moderate_discussion`]:go[`ModerateDiscussion`]:php[`moderateDiscussion`] edits and deletes the messages of others. Without it, nobody may.

### Revoking a colleague's AI access

If your users connect AI tools to the panel, an admin may see and revoke their [access tokens](../ai-and-api/access-tokens.md) and the AI tools that they connected. Add this ability to the policy of your users' resource:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/revoke-ai-access]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/team.go#users-and-access/policies/revoke-ai-access]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/app/Policies/RevokesAiAccess.php#users-and-access/policies/revoke-ai-access]{meta='title="app/Policies/UserPolicy.php"'}

Both are on the user's View page. Without :rust[`revoke_ai_access`]:go[`RevokeAIAccess`]:php[`revokeAiAccess`], nobody sees those of another user.

### Letting guests read

In a panel that is [open to guests](authorization.md#guest-access), :rust[`view_any` and `view` may take a user who is missing, as an `Option<&User>`]:go[use `GuestViewAny` and `GuestView` instead of `ViewAny` and `View`]. The other abilities always need a user who is logged in.

## Access to pages

A page of your own asks two questions: who may open it, and who may save its form.

:::rust
| Page | Open | Save |
|---|---|---|
| [Page with a form](../panels/custom-pages.md#access) | `policy` | `authorize_submit` |
| [Page of a record](../resources/record-pages.md) | `policy`, after the resource's own check | `authorize_submit` |
| [Page with your own component](../panels/custom-pages.md) | `authorize` | `authorize` of each handler |
| [Dashboard](../widgets/dashboards.md) | `authorize` | |
:::

:::go
| Page | Open | Save |
|---|---|---|
| [Page with a form](../panels/custom-pages.md#access) | The function you pass to `NewPage` | `SubmitFor` |
| [Page of a record](../resources/record-pages.md) | `VisibleFor`, after the resource's own check | `SubmitFor` |
| [Page with your own component](../panels/custom-pages.md) | `Authorize` | `Authorize` of each handler |
| [Dashboard](../widgets/dashboards.md) | `VisibleFor` | |
:::

:::php
| Page | Open | Save |
|---|---|---|
| [Page with a form](../panels/custom-pages.md#access) | `ability` | `submitAbility` |
| [Page of a record](../resources/record-pages.md) | `ability`, after the resource's own check | `submitAbility` |
| [Page with your own component](../panels/custom-pages.md) | `ability` | A check in each handler |
:::

To open a page, a user must pass :rust[its `policy`, or the `authorize` method of a page with your own component. Users]:go[the function that you give to `NewPage`, or the page's `VisibleFor` or `Authorize` method. Users]:php[its `ability`. The policy of the model in `abilityModel` answers it, or a gate if the page names no model. Users] who are refused don't see the page in the sidebar.

To save the form, they must also pass :rust[`authorize_submit`]:go[`SubmitFor`]:php[`submitAbility`]. If you leave it out, everyone who may open the page may save it. :rust[On the page of a record, the default is the users who may edit the record.]:go[On the page of a record, the default is the users who may edit the record.]:php[On the page of a record, the default is the users who may edit the record.] A user who may open the page but not save it sees the form without being able to change it.

A handler only runs for a user who may also open the page. The pages linked in the table show an example of each.

:::rust
A page with a discussion names its moderators with `moderate_discussion`.
:::

:::go
A page with a discussion names its moderators with `ModerateDiscussionFor`.
:::

## Access to actions

An [action](../actions/index.md) :rust[asks its own `authorize` method, not the resource's policy. The method receives the user and what the action works on:]:go[asks its own `Authorize` method, not the resource's policy. The method receives the user and what the action works on:]:php[names an ability in its `ability` method, and Halogen asks the policy for it. The policy's method receives the user and what the action works on:]

- An action on a row, or on a selection, receives each record.
- An action in a form receives the record:rust[, or `None` on the Create page.]:go[, or `nil` on the Create page.]:php[. On the Create page there is none, so an ability that takes a record keeps the action off that page.]
- An action of a page, a resource or the panel has no record.

:::rust
Which trait you implement decides this:

| Where the action is | Trait |
|---|---|
| A row | `Action` |
| A selection, one record at a time | `BulkAction` |
| A selection, all records together | `BulkCollectionAction` |
| A form | `FormAction` |
| A list, without a record | `ResourceAction` |
| A page of your own | `PageAction` |
| The panel, such as its user menu | `PanelAction` |
| The rows, selections or lists of many resources | `PanelRecordAction`, `PanelBulkAction`, `PanelResourceAction` |
:::

:::php
Which class you extend decides this:

| Where the action is | Class |
|---|---|
| A row | `Action` |
| A selection, one record at a time | `BulkAction` |
| A selection, all records together | `BulkCollectionAction` |
| A form | `FormAction` |
| A list, without a record | `ResourceAction` |
| A page of your own, or the user menu | `PageAction` |

An action without a record asks the policy of the resource's model. A `PageAction` names the model in `abilityModel`.
:::

The built-in actions, such as Edit and Delete, already ask the policy. If your own action needs the same answer, :rust[ask the policy too]:go[ask the policy too]:php[name the same ability]. This one empties the notes of an order, for the users who may edit it:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/reuse]{meta='title="src/admin/actions/clear_notes.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/clear_notes.go#users-and-access/policies/reuse]{meta='title="admin/clear_notes.go"'}

::include[../../php/examples/shop/docs/app/Policies/Reuse/ClearNotes.php#users-and-access/policies/reuse]{meta='title="app/Admin/Actions/ClearNotes.php"'}

:::rust
The `check` method of a resource asks for one record. Use `check_create` to ask whether a user may create one, and `check_export` whether they may export the list.
:::

## Access to other parts of the panel

:rust[Many parts have a `visible_for` method that takes an ability. A user who is refused doesn't see the part, and its data isn't sent to the browser:]:go[Many parts have a `VisibleFor` method that takes an ability. A user who is refused doesn't see the part, and its data isn't sent to the browser:]:php[Fields and [columns](../tables/columns.md) have a `visibleFor` method that takes an ability. A user who is refused doesn't see the field, and its value isn't sent to the browser.]

:::rust
- [Fields](authorization.md#field-authorization), [columns](../tables/columns.md) and [entries](../infolists/entries.md)
- [Links in actions](../actions/index.md) and in the [navigation](../panels/navigation.md)
- [Widgets](../widgets/index.md)
- [Render hooks](../customization/render-hooks.md)
- The [assistant](../ai-and-api/assistant.md)

Two features of the panel have a method of their own. `share_screens_for` chooses who may share an [assistant screen](../ai-and-api/assistant-screens.md), and `activity_log_page` chooses who may open the [activity log](../resources/activity-log.md).
:::

:::go
- [Fields](authorization.md#field-authorization), [columns](../tables/columns.md) and [entries](../infolists/entries.md)
- [Links in actions](../actions/index.md) and in the [navigation](../panels/navigation.md)
- [Widgets](../widgets/index.md)
- [Render hooks](../customization/render-hooks.md)
- The [assistant](../ai-and-api/assistant.md)

Two features of the panel have a method of their own. `ShareScreensFor` chooses who may share an [assistant screen](../ai-and-api/assistant-screens.md), and `ActivityLogPage` chooses who may open the [activity log](../resources/activity-log.md).
:::

:::php
You may name any method of the policy, as the [authorization page](authorization.md#field-authorization) shows.
:::

## Available methods

You always need these:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| List | `view_any` | `ViewAny` | `viewAny` | See the list. |
| Create | `create` | `Create` | `create` | Add a record. |
| Edit | `update` | `Update` | `update` | Change a record. |
| Delete | `delete` | `Delete` | `delete` | Delete a record. |

These depend on what the resource offers:

| Option | Rust | Go | PHP | Without it |
|---|---|---|---|---|
| Trash | `restore`, `force_delete` | `Restore`, `ForceDelete` | `restore`, `forceDelete` | Needed with soft deletes. |
| Order | `reorder` | `Reorder` |  | Needed for a reorderable table. |
| View | `view` | `View` | `view` | Users who may edit may read. |
| Copy | `replicate` | `Replicate` | `replicate` | Users who may read a record and create one may copy it. They always need both. |
| History | `view_activity` | `ViewActivity` |  | Users who may read may see it. |
| Export | `export` | `Export` | `export` | Users who may list may export. They always need the list. |
| Import | `import` | `Import` | `import` | Users who may create may import. If it only updates, users who may list may. |
| Sharing views | `share_views` | `ShareViews` |  | Nobody. |
| Writing | `discuss` | `Discuss` | `discuss` | Users who may read may write. |
| Moderating | `moderate_discussion` | `ModerateDiscussion` | `moderateDiscussion` | Nobody. |
| AI access | `revoke_ai_access` | `RevokeAIAccess` | `revokeAiAccess` | Nobody. |
| Guests | `view_any`, `view` | `GuestViewAny`, `GuestView` |  | Guests see nothing. |
