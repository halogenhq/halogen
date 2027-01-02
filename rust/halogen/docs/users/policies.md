# Policies

See every question that a policy may answer, and what Halogen does when you leave one out.

## Introduction

A policy says what a user may do with one kind of record. It answers one question at a time, and each question is called an ability. Most policies answer these four:

```rs title="src/models/order.rs"
use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _order: &Order) -> bool {
        true
    }

    pub fn delete(user: &User, _order: &Order) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes an order.")
        }
    }
}
```

This page lists every ability that Halogen asks about, and what happens when your policy doesn't have it. If you haven't written a policy yet, start with [Authorization](authorization.md). That page also shows how to give a reason, how to limit the records that a user sees, and how to use [Spatie's roles and permissions](authorization.md#roles-and-permissions).

## Abilities of a resource

### Listing, creating, editing and deleting

- `view_any` opens the list. It also decides whether the resource appears in the sidebar, in the search, and in the selects of other forms. A bulk action needs it too. Everyone it allows sees the title of each record in the list, even of one they can't open.
- `create` adds a record, also from the form of a select.
- `update` changes a record, also from an editable column of the table.
- `delete` deletes a record. When a user deletes several, Halogen asks about each one.

Every resource with a model needs all four. If you forget one, your application doesn't compile, so no operation stays open by accident.

A resource that [reads from another service](../resources/custom-data-sources.md) only needs `view_any`, and the abilities for what its store can do.

### Reading a record, its history and the trash

You may add the other abilities when you need them. Here, the staff can't open an archived product, and nobody may delete a product for good:

```rs title="src/models/product.rs"
use laravel::auth::policy;

use crate::models::{Product, ProductStatus, User};

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view(user: &User, product: &Product) -> bool {
        user.is_admin() || product.status != ProductStatus::Archived
    }

    pub fn view_activity(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }

    pub fn restore(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }

    pub fn force_delete(_user: &User, _product: &Product) -> bool {
        false
    }
}
```

- `view` opens a record to read it. Without it, the users who may edit a record may also read it.
- `replicate` limits which records may be [copied](../actions/built-in-actions.md#copying-a-record). Without it, everyone who may read a record and create one may copy it. A copy always needs both of these.
- `view_activity` shows the record's [history](../resources/activity-log.md). Without it, everyone who may read the record sees it.
- `restore` takes a record out of the trash, and `force_delete` removes it for good. You need both if your model uses [soft deletes](../resources/deleting-records.md).

### Working with the whole list

These abilities are about the list, so they don't receive a record:

```rs title="src/models/category.rs"
use laravel::auth::policy;

use crate::models::User;

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn reorder(user: &User) -> bool {
        user.is_admin()
    }

    pub fn export(user: &User) -> bool {
        user.is_admin()
    }

    pub fn import(user: &User) -> bool {
        user.is_admin()
    }

    pub fn share_views(user: &User) -> bool {
        user.is_admin()
    }
}
```

- `reorder` lets a user [drag the rows](../tables/reordering.md) into another order. You need it if the table is reorderable.
- `export` downloads the list as a [file](../resources/exporting.md). Without it, everyone who may see the list may export it. A user who can't see the list can never export it.
- `import` adds records from a [file](../resources/importing.md). Without it, the users who may create a record may import. If the import only updates records, the users who may see the list may run it.
- `share_views` shares a [saved view](../tables/tabs-and-saved-views.md) with the team. Without it, nobody may share one.

An import also asks `create` or `update` for each row of the file.

### Discussing a record

If your team may [discuss a record](../panels/collaboration.md), you may choose who writes, and who looks after the messages:

```rs title="src/models/order.rs"
use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn discuss(_user: &User, order: &Order) -> Access {
        if order.status.is_open() {
            Access::allow()
        } else {
            Access::deny("This order's discussion is closed.")
        }
    }

    pub fn moderate_discussion(user: &User, _order: &Order) -> bool {
        user.is_admin()
    }
}
```

- `discuss` posts a message or a reply. Without it, everyone who may read the record may write.
- `moderate_discussion` edits and deletes the messages of others. Without it, nobody may.

### Revoking a colleague's AI access

If your users connect AI tools to the panel, you may let an admin see and revoke their [access tokens](../ai-and-api/access-tokens.md) and the AI tools that they connected. Add this ability to the policy of your users' resource:

```rs title="src/models/user.rs"
use laravel::auth::policy;

use crate::models::User;

pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub fn revoke_ai_access(user: &User, _member: &User) -> bool {
        user.is_admin()
    }
}
```

The admin finds both on the user's View page. Without `revoke_ai_access`, nobody sees those of another user.

### Letting guests read

In a panel that is [open to guests](authorization.md#guest-access), `view_any` and `view` may take a user who is missing, as an `Option<&User>`. The other abilities always need a user who is logged in.

## Access to pages

A page of your own asks two questions: who may open it, and who may save its form.

| Page | Open | Save |
|---|---|---|
| [Page with a form](../panels/custom-pages.md#access) | `policy` | `authorize_submit` |
| [Page of a record](../resources/record-pages.md) | `policy`, after the resource's own check | `authorize_submit` |
| [Page with your own component](../panels/custom-pages.md) | `authorize` | `authorize` of each handler |
| [Dashboard](../widgets/dashboards.md) | `authorize` | |

To open a page, a user must pass its `policy`, or the `authorize` method of a page with your own component. A user who is refused doesn't see the page in the sidebar.

To save the form, they must also pass `authorize_submit`. By default, everyone who may open the page may save it. On the page of a record, the default is the users who may edit the record. A user who may open the page but not save it sees the form and can't change it.

A handler only runs for a user who may also open the page.

If a page has a discussion, name its moderators with `moderate_discussion`. Without it, there are none.

## Access to actions

An [action](../actions/index.md) asks its own `authorize` method, not the resource's policy. The method receives the user and what the action works on:

- An action on a row, or on a selection, receives each record.
- An action in a form receives the record, or `None` on the Create page.
- An action of a page, a resource or the panel has no record.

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

The built-in actions, such as Edit and Delete, already ask the policy. If your own action needs the same answer, ask the policy too. This one empties the notes of an order, for the users who may edit it:

```rs title="src/admin/actions/clear_notes.rs"
use halogen::action::Action;
use halogen::{ActionResult, ModelResource, RecordAbility};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, User};

#[derive(halogen::Action)]
pub struct ClearNotes;

impl Action for ClearNotes {
    type Model = Order;
    type User = User;
    type Input = ();

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        OrderResource::check(user, order, RecordAbility::Update).await
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().notes(None::<String>).await?;
        Ok(ActionResult::success("The notes are gone."))
    }
}
```

The `check` method of a resource asks for one record. Use `check_create` to ask whether a user may create one, and `check_export` whether they may export the list.

## Access to other parts of the panel

Many parts have a `visible_for` method that takes an ability. A user who is refused doesn't see the part, and its data isn't sent to the browser:

- [Fields](authorization.md#field-authorization), [columns](../tables/columns.md) and [entries](../infolists/entries.md)
- [Links in actions](../actions/index.md) and in the [navigation](../panels/navigation.md)
- [Widgets](../widgets/index.md)
- [Render hooks](../customization/render-hooks.md)
- The [assistant](../ai-and-api/assistant.md)

Two features have methods of their own. `share_screens_for` chooses who may share an [assistant screen](../ai-and-api/assistant-screens.md), and `activity_log_page` chooses who may open the [activity log](../resources/activity-log.md). `activity_log_export` chooses who may export it.

## Available methods

You always need these:

| Option | Method | Does |
|---|---|---|
| List | `view_any` | See the list. |
| Create | `create` | Add a record. |
| Edit | `update` | Change a record. |
| Delete | `delete` | Delete a record. |

These depend on what the resource offers:

| Option | Method | Without it |
|---|---|---|
| Trash | `restore`, `force_delete` | Needed with soft deletes. |
| Order | `reorder` | Needed for a reorderable table. |
| View | `view` | Users who may edit may read. |
| Copy | `replicate` | Users who may read a record and create one may copy it. They always need both. |
| History | `view_activity` | Users who may read may see it. |
| Export | `export` | Users who may list may export. They always need the list. |
| Import | `import` | Users who may create may import. If it only updates, users who may list may. |
| Sharing views | `share_views` | Nobody. |
| Writing | `discuss` | Users who may read may write. |
| Moderating | `moderate_discussion` | Nobody. |
| AI access | `revoke_ai_access` | Nobody. |
| Guests | `view_any`, `view` | Guests see nothing. |
