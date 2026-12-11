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

Halogen checks policy abilities at the operation they protect, including requests made directly to an endpoint.

## Policy signatures

Policy methods take a user and, where needed, a record:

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

A method may be synchronous or asynchronous and return `bool`, `Access` or a framework result of either. Required resource methods are checked at compilation. `Access` can include a denial message. Decisions are reused within their request rather than across users or later requests.

[Policies and record scopes](../concepts/authorization.md) explains how query restrictions run before record abilities. Application abilities such as `ship` are invoked explicitly by your action or field rule.

## Panel and presentation abilities

| Registration | Arguments | Check and denial |
|---|---|---|
| `Panel::new` | User | Login and protected requests; credential refusal or `403` |
| MFA `required_for` | User | An allowed result requires enrollment |
| `activity_log_page` | User | Omit item; refuse page |
| Navigation or menu `visible_for` | User | Omit item |
| Render-hook visibility | User | Omit content |
| Widget `visible_for` | User | Omit widget and skip its content |

Presentation abilities don't authorize a destination. Its page, resource or handler still checks access.

## Resource abilities

For an Order resource, record arguments are `&Order`:

| Ability | Arguments | Required or default | Operations |
|---|---|---|---|
| `view_any` | User | Required | List, search, filters, tabs and related lookups |
| `create` | User | Required | Create form, store and related option creation |
| `update` | User, record | Required | Edit, update, editable cells and relationship mutations |
| `delete` | User, record | Required | Single and bulk deletion |
| `view` | User, record | Required with `view = true`; otherwise read uses update | View and related pages |
| `restore` | User, record | Required with soft deletes | Restore and delete undo |
| `force_delete` | User, record | Required with soft deletes | Permanent deletion |
| `reorder` | User | Required for reorderable tables | Drag controls and reorder writes |
| `export` | User | Allowed after list access | Export request, execution and download |
| `import` | User | Create, or list access for update-only imports | Import workflow |
| `share_views` | User | Denied | Shared saved views |
| `view_activity` | User, record | Resource read access | Record activity |
| `discuss` | User, record | Resource read access | Posts and replies |
| `moderate_discussion` | User, record | Denied | Other authors' messages |
| `revoke_ai_access` | User, record | Denied | Another user's clients and tokens |

Resource and tenant scopes resolve records before these checks. Write policies receive the stored record; validated input restrictions belong in rules and field authorization. Export and import authorization repeats when queued work and downloads run.

### Related records

A relation manager requires the owner's update access on Edit or read access on View. Its rows also pass the related resource's list scope and policy. Creating, updating, associating and deleting related records use the corresponding related abilities. An authorized parent doesn't grant unrestricted related access.

## Fields, columns and entries

| Setter | Arguments | Denial |
|---|---|---|
| Field or layout `visible_for` | User | Omit component and values; reject their writes |
| Field `editable_for` | User | Read-only; skip validation and writing |
| Column `visible_for` | User | Omit values and remove search/sort/filter access |
| Entry `visible_for` | User | Omit entry and value |

These abilities take no record. Record-dependent display callbacks aren't policy substitutes. [Field authorization](../forms/field-authorization.md) details forged-input behavior.

## Pages and dashboards

| Check | Arguments | Default and denial |
|---|---|---|
| Schema-page `policy` | User | Required; omitted item and `403` |
| Record-page `policy` | User, record | Resource read ability |
| Schema-page `authorize_submit` | User | Allowed after page access; read-only on denial |
| Record-page `authorize_submit` | User, record | Resource update ability |
| Custom-page `authorize` | User | Required; protects props, handlers and header actions |
| Dashboard `authorize` | User | Allowed; protects page and deferred content |

A denied submit never reaches its handler. Read-only pages can still expose sensitive input, so choose page admission separately from write admission.

## Actions

| Trait | Authorization arguments |
|---|---|
| `Action<R>` | User, record |
| `BulkAction<R>`, `BulkCollectionAction<R>` | User, each selected record |
| `ResourceAction<R>` | User |
| `PageAction<P>` | User |
| `UserMenuAction<U>` | User |
| `FormAction<M>` | User, optional record; absent on Create |

Each trait requires authorization. Actions resolve scoped records and repeat checks on execution. Bulk workflows skip denied records according to their action contract. Defining an action's appearance doesn't authorize it.

## Discussions

Context read access controls discussion reads and mention candidates. Resource `discuss` defaults to read access; moderation defaults to denied. Authors can edit or delete their own messages, while moderation permits work on other authors' messages. Schema-page admission permits reading and posting; its moderation method defaults to false.

## Impersonation

`HasImpersonation::can_impersonate` controls the actor and `can_be_impersonated` the target. Starting also checks target panel admission. Both are user-model methods rather than resource policy methods.

## AI access

Client grants, resource AI configuration and the equivalent panel ability must all allow an operation. Record checks still apply. A grant can narrow the user's access but cannot expand it. Users manage their own grants on the profile; `revoke_ai_access` controls another user's grants.

## Guests

Nullable user arguments run with `None` under guest access. Methods requiring `&User` deny guests without running. Resource read policies and query, filter, search, tab, column, entry and navigation rules follow that distinction.


## See also

- How-to: [Authorize resources](../resources/authorization.md)
- How-to: [Control field access](../forms/field-authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
