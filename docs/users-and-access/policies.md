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

Look up the policy methods Halogen checks, their arguments and defaults, and the requests they protect.

## Policy signatures

Mark a policy implementation with Laravel for Rust's `#[policy]`. Methods take the user first and a record when needed. They may be asynchronous and return `bool`, `Access`, or a `laravel::Result` of either. This example defines Shop's order abilities:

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

Required resource methods are checked at compile time. Optional methods use the defaults listed below when absent. Denial messages appear in the relevant `403`, action toast or read-only page alert. Decisions are reused only within the request that asks for them.

Application abilities such as `ship` are called explicitly by your actions or field rules through a path such as `OrderPolicy::ship`. [Authorization](../core-concepts/authorization.md) explains the policy model.

## The panel

These builders accept a policy method without a record, such as `AdminPolicy::view_panel`:

| Where | Check | Denial or result |
|---|---|---|
| `Panel::new(ability)` | Password login and each protected authenticated request | Uniform credential error at login; `403` on protected requests |
| `MultiFactorAuthentication::required_for(ability)` | Authenticated requests | An allowed user without a factor must enroll; denial leaves enrollment optional |
| `Panel::activity_log_page(ability)` | Activity page and navigation item | No item; page returns `403` |
| `NavigationItem::visible_for(ability)` | Sidebar construction | Item omitted |
| `MenuItem::visible_for(ability)` | User menu construction | Item omitted |
| Render hook `visible(ability)` | Hook rendering | Component omitted; guests cannot see it |
| Widget `visible_for(ability)` | Initial load and data reloads | Widget omitted; its content does not run |

See [Decide who may use a panel](panel-access.md), [Multi-factor authentication](mfa.md) and [Keep an activity log](../realtime-and-collaboration/activity-log.md) for configuration.

## Resources

For `#[halogen::resource(model = Order, policy = OrderPolicy)]`, user arguments are `&User` and record arguments are `&Order`:

| Method | Arguments | Required or default | Checked for |
|---|---|---|---|
| `view_any` | User | Required | List reads, searches, filters, tabs, selections and column updates; resource lookups and related-record lists |
| `create` | User | Required | Create page, record creation and relationship create-option forms |
| `update` | User, record | Required | Edit page, updates, editable cells, live edit fields and relation mutations |
| `delete` | User, record | Required | Single and bulk deletes |
| `view` | User, record | Required with `view = true`; otherwise reads use `update` | View page, relation pages and searchable record links |
| `restore` | User, record | Required with `soft_deletes` | Restores, including delete undo |
| `force_delete` | User, record | Required with `soft_deletes` | Permanent deletion of trashed records |
| `reorder` | User | Required for a reorderable table | Drag controls and reorder writes |
| `export` | User | Allowed after `view_any` | Export controls, requests and jobs |
| `import` | User | `create`, or `view_any` for update-only imports | Import controls, requests and jobs |
| `share_views` | User | Denied | Sharing saved views |
| `view_activity` | User, record | Resource read ability | Activity on a record's View page |
| `discuss` | User, record | Resource read ability | [Discussion](#discussions) posts and replies |
| `moderate_discussion` | User, record | Denied | Changes to other authors' messages |
| `revoke_ai_access` | User, record | Denied | Viewing and revoking another user's tokens and connected clients |

The resource's [`query` scope](../resources/scoping.md) and tenant scope constrain records before policy checks. Write policies receive the stored record. Validate submitted values in the resource's [`rules`](../forms/validation.md), including restrictions on related records a user can choose.

Row read, update and delete decisions determine available links and actions. Resource lookups also enforce `view_any`, including [global search](../resources/global-search.md), dashboard and rich-editor lookups, and relationship entries. Export and import requests repeat authorization when starting, running and downloading work, including queued jobs.

The task guides cover [soft deletes](../resources/soft-deletes.md), [reordering](../tables/reordering.md), [exports](../resources/exports.md), [imports](../resources/imports.md) and [shared views](../tables/saved-views.md). The panel-wide Activity page omits records the user cannot read.

### Relation managers

A manager applies the related resource's policy and scope to its rows. The owner requires `update` on an Edit page or read access on a View or relation page. The related policy then checks `view_any` to list, `create` to create, `update` to edit or change associations, and `delete` to delete. [Manage related records](../resources/relation-managers.md) describes these operations.

## Fields, columns and entries

These builders take abilities without a record:

| Builder | On denial | Enforcement |
|---|---|---|
| Field `visible_for(ability)` | Field and value omitted | Form construction and save validation |
| Field `editable_for(ability)` | Field read-only | Form construction and save validation |
| Layout `visible_for(ability)` | Layout and its fields omitted | Form construction and save validation |
| Column `visible_when(ability)` | Column and data omitted, including search, sort and filter whitelists | Data reads |
| Entry `visible_for(ability)` | Entry and value omitted | Data reads |

Hidden and read-only fields are neither validated nor written by a save. [Control who sees and changes a field](../forms/field-authorization.md) covers field rules.

## Pages and dashboards

| Method or attribute | Arguments | Default | On denial |
|---|---|---|---|
| Schema page `#[halogen::page(policy = ..)]` | User | Required | No item; page requests return `403` |
| Record page `policy` | User, record | Resource read ability | No item; page requests return `403` |
| Schema page `authorize_submit` | User | Allowed | Form read-only with an alert; submit returns `403` |
| Record page `authorize_submit` | User, record | Resource `update` | Form read-only; submit returns `403` |
| Custom page `authorize` | User | Required | No item; page, filter options and header actions return `403` |
| Dashboard `authorize` | User | Allowed | No item; page, filter options and header actions return `403` |

[Build a page from fields, tables and widgets](../panels/schema-pages.md) shows page-level authorization.

## Actions

Every action trait requires `authorize`; these signatures use `Order` as the resource model:

| Trait | Arguments |
|---|---|
| `Action<R>` | `&User, &Order` |
| `BulkAction<R>`, `BulkCollectionAction<R>` | `&User, &Order` for each selected record |
| `ResourceAction<R>` | `&User` |
| `PageAction<P>` | `&User` |
| `UserMenuAction<User>` | `&User` |
| `FormAction<Order>` | `&User, Option<&Order>`; `None` on Create |

An implementation can delegate to a policy ability; Shop's shipping action calls `OrderPolicy::ship`. A record action resolves the record within scope and checks that the user is offered the action before running. Bulk actions skip records authorization refuses. [Write an action](../actions/write-an-action.md) covers these checks.

## Discussions

Discussion reads require the context's read access: the record's `view`, `update` when reached through Edit alone, or the page's own access. Posting and replying use `discuss`, defaulting to resource read access. Authors may edit or delete their messages; `moderate_discussion` permits those operations on other authors' messages. Mention choices include only users who can read the context.

On a schema page, everyone admitted to the page may read and post. The page's `moderate_discussion(user: &User)` controls other authors' messages and defaults to `false`. [Discuss records and pages](../realtime-and-collaboration/discussions.md) covers setup.

## Impersonation

`HasImpersonation::can_impersonate` and `can_be_impersonated` are methods on the user model. Starting impersonation also checks panel admission for the target. [Impersonate users](impersonation.md) describes the action and session behavior.

## AI access

An AI operation needs resource AI access, a client grant covering the operation and resource, and the policy ability required for the equivalent panel operation. Per-record checks still apply. Grants restrict user access and cannot expand it. This applies to the MCP tools, HTTP API and in-panel assistant described in [AI and APIs](../ai-and-apis/index.md).

For user resources, `revoke_ai_access` governs another user's tokens and clients. Users manage their own access on the [profile](profile.md#manage-ai-access).

## Guests

With [guest access](guest-access.md), methods accepting `Option<&User>` run with `None`. Methods requiring `&User` deny guests without running. This applies to resource read policies and query, filter, search, tab and ternary hooks, column visibility, entry visibility and navigation visibility.

## See also

- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
