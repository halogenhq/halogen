---
title: Policy methods
description: Look up authorization methods, their arguments, defaults and the requests that check them.
type: reference
related:
  - core-concepts/authorization
  - resources/authorization
  - forms/field-authorization
  - users-and-access/guest-access
  - testing/authorization
prerequisites:
  - core-concepts/authorization
filament: Policies
---

Halogen authorizes through Laravel for Rust's policies: plain methods on a struct marked `#[policy]`, which this page lists by where Halogen calls them.

## How Halogen calls a policy method

A policy method takes the user first, as `&User`, and the record second when it has one, as `&Order`. It returns `bool` or `Access`, or a `laravel::Result` of either, and may be `async`. Shop's order policy:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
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
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes an order."),
        }
    }

    pub fn ship(_user: &User, order: &Order) -> Access {
        match order.status.is_open() {
            true => Access::allow(),
            false => Access::deny("Only a pending or processing order ships."),
        }
    }
}
# fn main() {}
```

- **Required methods** are called by name, so a policy that lacks one fails to compile, naming every method the resource needs.
- **Optional methods** are called when the policy has them, and their default stands in when it doesn't.
- **The message of a denial** shows where the user meets it: as the `403`'s message, the toast of a refused action, or the alert of a read-only page.
- **Guests.** A method that takes `&User` denies a guest without running. One that takes `Option<&User>` runs for a guest with `None`, in a panel with [guest access](guest-access.md).
- **Every request checks afresh.** No answer is cached beyond the request that asked.

Methods such as `ship` are yours: your actions and fields call them by path, as `OrderPolicy::ship`.

## The panel

These take a policy method without a record, as a function path such as `AdminPolicy::view_panel`:

| Where | Called | If it denies |
|---|---|---|
| `Panel::new(ability)` | At the login, and on every request of a logged-in user | The login answers as for a wrong password; a request gets `403` ([Decide who may use a panel](panel-access.md)) |
| `MultiFactorAuthentication::required_for(ability)` | On every logged-in request | Nothing; if it allows, a user without a second factor sees the set-up page ([Multi-factor authentication](mfa.md)) |
| `Panel::activity_log_page(ability)` | Before the Activity page and its item | No item; the page is `403` ([Keep an activity log](../realtime-and-collaboration/activity-log.md)) |
| `NavigationItem::visible(ability)` | As the sidebar is built | The item doesn't show |
| `MenuItem::visible(ability)` | As the user menu is built | The item doesn't show |
| A render hook's `visible(ability)` | As the hook's place renders | The component doesn't render; guests never see it |
| A widget's `can_view(ability)` | Before the widget and every reload of its data | The widget doesn't show and its content never runs |

## Resources

`#[halogen::resource(model = Order, policy = OrderPolicy)]` calls these methods of its policy:

| Method | Arguments | Required | Default |
|---|---|---|---|
| `view_any` | `&User` | Yes | |
| `create` | `&User` | Yes | |
| `update` | `&User, &Order` | Yes | |
| `delete` | `&User, &Order` | Yes | |
| `view` | `&User, &Order` | With `view = true` | Without `view = true`, read checks use `update` |
| `restore` | `&User, &Order` | With `soft_deletes` | |
| `force_delete` | `&User, &Order` | With `soft_deletes` | |
| `reorder` | `&User` | With a reorderable table | |
| `export` | `&User` | No | Allowed, after `view_any` |
| `import` | `&User` | No | `create`, or `view_any` for an import that only updates |
| `share_views` | `&User` | No | Denied |
| `view_activity` | `&User, &Order` | No | The resource’s read access: `view`, or `update` |
| `discuss` | `&User, &Order` | No | The read access: `view`, or `update` |
| `moderate_discussion` | `&User, &Order` | No | Denied |

Before a write, record policy checks receive the stored record. Records first pass through the resource’s [`query` scope](../resources/scoping.md), within the request’s tenant when the panel has tenants. A rule about what the user writes, such as who may become an order's customer, belongs in the resource's [`rules`](../forms/validation.md).

### When each is called

- **`view_any`** before the list and every request of it: its search, filters, tabs, exports, selections and column updates. Also before [global search](../resources/global-search.md) searches the resource, before a dashboard's or a rich editor's lookup of its records, and before a View page's relationship entry lists them.
- **`create`** before the create page, every create, and a relationship select's create-option form.
- **`view`**, or `update` without `view = true`, before the View page and its relation pages. A global search result needs `view` or `update`.
- **`update`** before the edit page, every update, an editable cell, a live field's request on the edit page, and an attach, detach, associate or dissociate in a relation manager.
- **`delete`** before every delete, single or in bulk.
- **`view`, `update` and `delete` of each row** decide which links and actions the row offers.
- **`restore`** and **`force_delete`** before each restore and permanent delete of a trashed record, single or in bulk, and the undo of a delete ([Delete, trash and restore records](../resources/soft-deletes.md)).
- **`reorder`** before each reordering is written, and the list offers dragging only to a user it allows ([Let users reorder records](../tables/reordering.md)).
- **`export`** and **`import`** decide whether the list offers **Export** and **Import**, and run again on every request that starts, downloads or runs the work, and in every job ([Export records](../resources/exports.md), [Import records](../resources/imports.md)).
- **`share_views`** decides whether the user may share their saved views of the list with others ([Save and share views](../tables/saved-views.md)).
- **`view_activity`** decides whether a record's View page shows its activity. The panel's Activity page leaves out the entries of records the user may not `view`.
- **`discuss`** and **`moderate_discussion`**: see [Discussions](#discussions).

### Relation managers

A relation manager reads through the related model's resource, so the related resource's policy and scope apply to every row. The owner record must allow `update` on its edit page, or its read access on its View page and relation pages. Then the related policy's `view_any` lists the rows, `create` creates, `update` edits, attaches, detaches, associates and dissociates, and `delete` deletes ([Manage related records](../resources/relation-managers.md)).

## Fields, columns and entries

These take a policy method without a record. Fields are checked when building the form and validating a save. Columns and entries are checked when their data is read:

| Where | If it denies |
|---|---|
| A field's `visible_to(ability)` | The field and its value are left out of the page, and a save neither validates nor writes it |
| A field's `editable_by(ability)` | The field shows read-only, and a save neither validates nor writes it |
| A layout component's `visible_to(ability)` | The component and every field in it are left out |
| A column's `visible_when(ability)` | The column and its data are omitted, including from search, sort and filter whitelists |
| An entry's `visible_to(ability)` | The entry and its value are left out |

[Control who sees and changes a field](../forms/field-authorization.md) covers them.

## Pages and dashboards

| Where | Arguments | If it denies |
|---|---|---|
| A schema page's `#[halogen::page(policy = ..)]` | `&User` | No item; the page and its requests are `403` |
| A record page's `policy` | `&User, &Order` | No item; the page and its requests are `403` |
| A schema page’s `authorize_submit` | `&User` | The form is read-only under an alert with the message, and a submit is `403` |
| A record page’s `authorize_submit` | `&User, &Order` | The form is read-only, and a submit is `403` |
| A custom page's or a dashboard's `authorize` | `&User` | No item; the page, its filters' options and its header actions are `403` |

A schema page’s `policy` and a custom page’s `authorize` are required. A dashboard’s `authorize` and a schema page’s `authorize_submit` allow access by default. A record page defaults to the resource’s `view` for access and `update` for submission. Override these methods to narrow access ([Build a page from fields, tables and widgets](../panels/schema-pages.md)).

## Actions

Each action trait requires `authorize`. The arguments depend on the action’s context:

| Trait | Arguments |
|---|---|
| `Action<R>` | `&User, &Order` |
| `BulkAction<R>`, `BulkCollectionAction<R>` | `&User, &Order`, for each selected record |
| `ResourceAction<R>` | `&User` |
| `PageAction<P>` | `&User` |
| `UserMenuAction<User>` | `&User` |
| `FormAction<Order>` | `&User, Option<&Order>`; no record on Create |

Most implementations call a policy method. Shop’s `MarkAsShipped` calls `OrderPolicy::ship`.
Before a record action runs, the panel finds the record within the resource’s scope
and checks that the record offers the action to the user.
A bulk action checks each selected record and skips those it refuses
([Write an action](../actions/write-an-action.md)).

## Discussions

A record's discussion follows its policy ([Discuss records and pages](../realtime-and-collaboration/discussions.md)):

- reading it needs the read access of its context: the record's `view`, or its `update` where the user reaches the record through its edit page alone, or a page's own access;
- posting and replying need `discuss`, which defaults to that read access;
- an author may edit or delete their own message; `moderate_discussion` permits this for other authors’ messages;
- the `@` picker offers only users who may read the context, checked through the policy for each.

A schema page with discussions lets everyone who may open it read and post.
Its `moderate_discussion(user: &User)` method controls editing and deleting other authors’
messages and defaults to `false`. It is a method on the page, with no record argument.

## Impersonation

Impersonation asks the user model rather than a policy, through `HasImpersonation`'s `can_impersonate` and `can_be_impersonated`, and the panel's access rule on the impersonated user ([Impersonate users](impersonation.md)).

## AI access

An AI client acts as a user, and Halogen asks the same policy methods it asks for that user in the panel. Each operation needs all three of:

- the resource's AI access, which names what AI clients may do with it at all;
- the client's grant, the scopes and resources of its token or its OAuth consent;
- the policy method the panel would call for the same operation, per record where the panel checks per record.

A grant narrows what the user may do and never widens it. The MCP tools, the HTTP API and the in-panel assistant call nothing else ([AI and APIs](../ai-and-apis/index.md)).

The user resource’s `revoke_ai_access` policy method controls whether an admin may see and revoke another user’s tokens and connected clients from their View page. A user manages their own on their [profile](profile.md#manage-ai-access).

## Guests

In a panel with [guest access](guest-access.md), a method that takes `Option<&User>` runs for a guest with `None`, and one that takes `&User` denies a guest without running. That holds for `view_any` and `view`, and for a resource's `query`, its filter, search, tab and ternary methods, a column's `visible_when`, an entry's `visible_to` and a navigation item's `visible`.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
