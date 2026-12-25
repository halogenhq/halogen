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

A policy says what a user may do with one kind of record. It answers one question at a time, and each question is called an ability. Most policies answer these four:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/orders.go#users-and-access/policies/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/app/Policies/OrderPolicy.php#users-and-access/policies/1]{meta='title="app/Policies/OrderPolicy.php"'}

This page lists every ability that Halogen asks about, and what happens when your policy doesn't have it. If you haven't written a policy yet, start with [Authorization](authorization.md). That page also shows how to give a reason, how to limit the records that a user sees, and how to use [Spatie's roles and permissions](authorization.md#roles-and-permissions).

## Abilities of a resource [#resource-abilities]

### Listing, creating, editing and deleting

- :rust[`view_any`]:go[`ViewAny`]:php[`viewAny`] opens the list. It also decides whether the resource appears in the sidebar, in the search, and in the selects of other forms. A bulk action needs it too. Everyone it allows sees the title of each record in the list, even of one they can't open.
- :rust[`create`]:go[`Create`]:php[`create`] adds a record, also from the form of a select.
- :rust[`update`]:go[`Update`]:php[`update`] changes a record, also from an editable column of the table.
- :rust[`delete`]:go[`Delete`]:php[`delete`] deletes a record. When a user deletes several, Halogen asks about each one.

:::rust
Every resource with a model needs all four. If you forget one, your application doesn't compile, so no operation stays open by accident.
:::

:::go
Every resource with a model needs all four. If you forget one, the panel fails to boot, so no operation stays open by accident.
:::

:::php
Every resource with a model needs `viewAny` and `delete`. It needs `create` if it has a Create page, and `update` if it has an Edit page or its policy has no `view`. If you forget one, the panel's test fails, and Laravel refuses the operation.
:::

:::rust
A resource that [reads from another service](../resources/custom-data-sources.md) only needs `view_any`, and the abilities for what its store can do.
:::

:::go
A resource that [reads from another service](../resources/custom-data-sources.md) only needs `ViewAny`, and the abilities for what its store can do. In a panel for guests, `GuestViewAny` may take the place of `ViewAny`.
:::

:::php
A resource that [reads from another service](../resources/custom-data-sources.md) only needs `viewAny`, `view` and the abilities for what its store can change.
:::

### Reading a record, its history and the trash

You may add the other abilities when you need them. Here, the staff can't open an archived product, and nobody may delete a product for good:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/records]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/products.go#users-and-access/policies/records]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Policies/ViewsProduct.php#users-and-access/policies/records]{meta='title="app/Policies/ProductPolicy.php"'}

- :rust[`view`]:go[`View`]:php[`view`] opens a record to read it. Without it, the users who may edit a record may also read it.
- :rust[`replicate`]:go[`Replicate`]:php[`replicate`] limits which records may be [copied](../actions/built-in-actions.md#copying-a-record). Without it, everyone who may read a record and create one may copy it. A copy always needs both of these.
- :rust[`view_activity`]:go[`ViewActivity`]:php[`viewActivity`] shows the record's [history](../resources/activity-log.md). Without it, everyone who may read the record sees it.
- :rust[`restore`]:go[`Restore`]:php[`restore`] takes a record out of the trash, and :rust[`force_delete`]:go[`ForceDelete`]:php[`forceDelete`] removes it for good. :rust[You need both if your model uses [soft deletes](../resources/deleting-records.md).]:go[You need both if your model uses [soft deletes](../resources/deleting-records.md).]:php[You need each one if your resource offers [its action](../resources/deleting-records.md).]

### Working with the whole list

These abilities are about the list, so they don't receive a record:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/lists]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/categories.go#users-and-access/policies/lists]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Policies/CategoryPolicy.php#users-and-access/policies/lists]{meta='title="app/Policies/CategoryPolicy.php"'}

- :rust[`reorder`]:go[`Reorder`]:php[`reorder`] lets a user [drag the rows](../tables/reordering.md) into another order. You need it if the table is reorderable.
- :rust[`export`]:go[`Export`]:php[`export`] downloads the list as a [file](../resources/exporting.md). Without it, everyone who may see the list may export it. A user who can't see the list can never export it.
- :rust[`import`]:go[`Import`]:php[`import`] adds records from a [file](../resources/importing.md). Without it, the users who may create a record may import. If the import only updates records, the users who may see the list may run it.
- :rust[`share_views`]:go[`ShareViews`]:php[`shareViews`] shares a [saved view](../tables/tabs-and-saved-views.md) with the team. Without it, nobody may share one.

An import also asks :rust[`create`]:go[`Create`]:php[`create`] or :rust[`update`]:go[`Update`]:php[`update`] for each row of the file.:php[ Its user must be able to see the list too.]

### Discussing a record

If your team may [discuss a record](../panels/collaboration.md), you may choose who writes, and who looks after the messages:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/discussions]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/discussions.go#users-and-access/policies/discussions]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#users-and-access/policies/discussions]{meta='title="app/Policies/OrderPolicy.php"'}

- :rust[`discuss`]:go[`Discuss`]:php[`discuss`] posts a message or a reply. Without it, everyone who may read the record may write.
- :rust[`moderate_discussion`]:go[`ModerateDiscussion`]:php[`moderateDiscussion`] edits and deletes the messages of others. Without it, nobody may.

### Revoking a colleague's AI access

If your users connect AI tools to the panel, you may let an admin see and revoke their [access tokens](../ai-and-api/access-tokens.md) and the AI tools that they connected. Add this ability to the policy of your users' resource:

::include[../../rust/examples/shop/docs/users-and-access/src/policies.rs#users-and-access/policies/revoke-ai-access]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/docs/users-and-access/policies/admin/team.go#users-and-access/policies/revoke-ai-access]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/app/Policies/RevokesAiAccess.php#users-and-access/policies/revoke-ai-access]{meta='title="app/Policies/UserPolicy.php"'}

The admin finds both on the user's View page. Without :rust[`revoke_ai_access`]:go[`RevokeAIAccess`]:php[`revokeAiAccess`], nobody sees those of another user.

### Letting guests read

In a panel that is [open to guests](authorization.md#guest-access), :rust[`view_any` and `view` may take a user who is missing, as an `Option<&User>`]:go[use `GuestViewAny` and `GuestView` instead of `ViewAny` and `View`]:php[`viewAny` and `view` may take a user who is missing, as a `?User`]. The other abilities always need a user who is logged in.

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
| [Dashboard](../widgets/dashboards.md) | `ability` | |
:::

To open a page, a user must pass :rust[its `policy`, or the `authorize` method of a page with your own component]:go[the function that you give to `NewPage`, or the page's `VisibleFor` or `Authorize` method]:php[its `ability`. Halogen asks the policy of the model in `abilityModel`, or a gate if the page names no model]. A user who is refused doesn't see the page in the sidebar.

To save the form, they must also pass :rust[`authorize_submit`]:go[`SubmitFor`]:php[`submitAbility`]. By default, everyone who may open the page may save it. On the page of a record, the default is the users who may edit the record. A user who may open the page but not save it sees the form and can't change it.

A handler only runs for a user who may also open the page.

:::rust
If a page has a discussion, name its moderators with `moderate_discussion`. Without it, there are none.
:::

:::go
If a page has a discussion, name its moderators with `ModerateDiscussionFor`. Without it, there are none.
:::

:::php
If a page has a discussion, name the ability of its moderators in `moderateDiscussionAbility`. Without it, there are none.
:::

## Access to actions

:rust[An [action](../actions/index.md) asks its own `authorize` method, not the resource's policy. The method receives the user and what the action works on:]:go[An [action](../actions/index.md) asks its own `Authorize` method, not the resource's policy. The method receives the user and what the action works on:]:php[An [action](../actions/index.md) names an ability in its `ability` method, and Halogen asks the policy for it. The policy's method receives the user and what the action works on:]

- An action on a row, or on a selection, receives each record.
- An action in a form receives the record:rust[, or `None` on the Create page.]:go[, or `nil` on the Create page.]:php[. The Create page has no record, so an ability that takes one keeps the action off that page.]
- An action of a page, a resource or the panel has no record.

:::rust
This depends on the trait that you implement:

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
This depends on the class that you extend:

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

Many parts have a :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] method that takes an ability. A user who is refused doesn't see the part, and its data isn't sent to the browser:

- [Fields](authorization.md#field-authorization), [columns](../tables/columns.md) and [entries](../infolists/entries.md)
- [Links in actions](../actions/index.md) and in the [navigation](../panels/navigation.md)
- [Widgets](../widgets/index.md)
- [Render hooks](../customization/render-hooks.md)
- The [assistant](../ai-and-api/assistant.md)

:::php
You may name any method of the policy, as [Authorization](authorization.md#field-authorization) shows. The assistant takes the name of a gate instead.
:::

Two features have a method of their own. :rust[`share_screens_for`]:go[`ShareScreensFor`]:php[`shareScreensFor`] chooses who may share an [assistant screen](../ai-and-api/assistant-screens.md), and :rust[`activity_log_page`]:go[`ActivityLogPage`]:php[`activityLogPageFor`] chooses who may open the [activity log](../resources/activity-log.md).

## Available methods

:rust[You always need these:]:go[You always need these:]:php[Most resources need these:]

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
| Order | `reorder` | `Reorder` | `reorder` | Needed for a reorderable table. |
| View | `view` | `View` | `view` | Users who may edit may read. |
| Copy | `replicate` | `Replicate` | `replicate` | Users who may read a record and create one may copy it. They always need both. |
| History | `view_activity` | `ViewActivity` | `viewActivity` | Users who may read may see it. |
| Export | `export` | `Export` | `export` | Users who may list may export. They always need the list. |
| Import | `import` | `Import` | `import` | Users who may create may import. If it only updates, users who may list may. |
| Sharing views | `share_views` | `ShareViews` | `shareViews` | Nobody. |
| Writing | `discuss` | `Discuss` | `discuss` | Users who may read may write. |
| Moderating | `moderate_discussion` | `ModerateDiscussion` | `moderateDiscussion` | Nobody. |
| AI access | `revoke_ai_access` | `RevokeAIAccess` | `revokeAiAccess` | Nobody. |
| Guests | `view_any`, `view` | `GuestViewAny`, `GuestView` | `viewAny`, `view` | Guests see nothing. |
