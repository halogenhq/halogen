---
title: Authorize a resource
description: Authorize resource operations with policies, list the abilities the panel checks, answer them ahead of the policies, and handle denials.
type: how-to
related:
  - resources/scoping
  - users-and-access/policies
  - forms/field-authorization
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: Resource authorization
---

A resource's policy decides which operations each panel user may perform, and its query scope limits the records they can reach. The panel lists every ability that its policies and pages decide, and a hook can answer an ability before its policy does.

Read [Authorization](../concepts/authorization.md) before attaching the policy to a [resource declaration](definition.md).

## Declare operation abilities

Shop lets staff read the catalog while admins maintain it:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Product, User};

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }
}

/// Whether the user may change the catalog, which only admins do.
fn keeps_catalog(user: &User) -> Access {
    match user.is_admin() {
        true => Access::allow(),
        false => Access::deny("Only an admin changes the catalog."),
    }
}
# fn main() {}
```

Name the policy with `policy = ProductPolicy`. An ability returns `bool`, `Access`, or a `laravel::Result` of either, synchronously or asynchronously. `Access::deny` gives the panel user a reason. A required method that the policy lacks fails compilation.

## Match abilities to requests

| Policy method | Guards |
|---|---|
| `view_any(user)` | The navigation item, the List page and the list's requests. |
| `create(user)` | The create page or modal, and its save. |
| `update(user, record)` | The edit page and its save, and the View page unless `view = true`. |
| `view(user, record)` | The View page when `view = true`. |
| `delete(user, record)` | Deleting one record, and each record of a bulk delete. |
| `restore`, `force_delete` | Recovering a soft-deleted record and deleting it for good. |
| `export(user)` | Exports, after `view_any`; optional. |
| `import(user)` | Imports; without it, `create`, or `view_any` for an import that only updates. |

A denied ability removes its controls. A denied page opened directly answers `403`. A refused write keeps the input and shows its reason. A record outside the resource's or the tenant's scope answers `404`, and no policy grants access past those bounds.

## Add user-dependent validation

Use `rules` for values whose validity depends on the acting user or the stored record:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, Rule, Rules, Select};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::new(Order::status).enum_options().required(),))
    }

    fn rules(user: &User, _order: Option<&Order>) -> Rules<Order> {
        match user.is_admin() {
            true => Rules::new(),
            false => Rules::new()
                .field(Order::status, [Rule::not_one_of([OrderStatus::Cancelled])]),
        }
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The record is `None` on Create. Typed rules run beside the fields' rules and report field errors. The boot rejects a rule for a column without a writable field. Use `Hidden::fill_on_create` for a value that the server supplies.

## Cover related operation paths

Custom actions authorize themselves, and fields use `visible_for` and `editable_for`. `Table::read_only_for` removes the actions and the selection for matching users and refuses their action requests. `form_locked` refuses a form's saves with a reason, beside the page's own authorization.

Creating a record through a relationship select checks the related resource's policy, rules and write path. Test these entry points with the same denied persona as the resource page.

## List the abilities that the panel checks

`Panel::abilities` lists every ability that the panel's policies and pages decide, for a screen of what each role may do or an audit of a release. For each resource it lists the policy methods that the resource's pages, writes and built-in actions call: `view_any`, `create`, `view` with `view = true`, `update`, `delete`, `restore` and `force_delete` for a resource that soft-deletes, and `export` and `import` for one that exports or imports. For each [schema page](../pages/schema-pages.md) it lists the method that the page's `policy` names, such as `AdminPolicy::view_settings`, and for each [custom page](../pages/custom-pages.md) its own `authorize`, named by the page's type, such as `ReportsPage::authorize`. Your plugins' resources and pages are among them.

This report lists each ability with what it allows a member of the team:

```rust,standalone_crate {title="src/admin/access.rs"}
# use app::*;
use halogen::{AbilitySubject, Panel};

use crate::models::User;

/// One line for each ability that the panel checks, with what it allows `member`.
pub async fn access_report(member: &User) -> laravel::Result<Vec<String>> {
    let panel = laravel::resolve::<Panel<User>>().await?;
    let mut lines = Vec::new();
    for ability in panel.abilities() {
        let subject = match ability.subject() {
            AbilitySubject::Resource(slug) | AbilitySubject::Page(slug) => slug,
        };
        let answer = match panel.allows(member, &ability).await? {
            Some(true) => "allowed",
            Some(false) => "denied",
            None => "depends on the record",
        };
        let method = ability.ability();
        lines.push(format!("{subject}: {}::{} {answer}", method.policy(), method.name()));
    }
    Ok(lines)
}
# fn main() {}
```

Each `PanelAbility` has a subject, `AbilitySubject::Resource` or `AbilitySubject::Page` with the slug that the panel serves it at, and a `PolicyAbility`: the policy's name as the declaration spells it, such as `ProductPolicy`, or a custom page's type, and the method's, such as `update` or `authorize`. `AnyPanel::allows` checks one for a user as the panel's pages check it, the hooks below included. It answers `None` for a method that takes a record, such as `update`, since only a record tells what it allows.

The policies and pages are told apart by name, so two policies called `ProductPolicy` in two modules share their abilities' names. Give each policy and each custom page of a panel a name of its own.

## Answer before the policies

`Panel::authorize_with` runs a hook before each check that `abilities` lists, as Laravel's `Gate::before` and a [policy's `before`](https://laravel.com/rust/docs/0.x/authorization#before) do. The hook receives the user and the `PolicyAbility`, and answers `Some(true)` to allow it, `Some(false)` to deny it, or `None` to let the policy decide:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, PolicyAbility};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).authorize_with(verified_catalog)
}

/// Keeps a team member whose email address isn't verified from changing the products.
async fn verified_catalog(
    user: &User,
    ability: PolicyAbility,
) -> laravel::Result<Option<bool>> {
    let changes_products = ability.policy() == "ProductPolicy"
        && matches!(ability.name(), "create" | "update" | "delete");
    Ok((changes_products && user.email_verified_at.is_none()).then_some(false))
}
# fn main() {}
```

A team member whose address isn't verified loses **New product**, **Edit** and **Delete** on the products, and a request sent anyway answers `403`. Every other check falls through to its policy. The hooks run in the order they were added, yours and your plugins', and the first answer decides. A guest skips them, as a guest skips a policy's `before`.

A custom page's `authorize` goes through the hooks as a policy method does: a hook that denies `ReportsPage::authorize` takes the page's item out of the navigation and answers `403` on the page, its header actions and its handlers.

A hook answers in its policy's place and nowhere else. The query scope and the tenant still bound every record, so a `Some(true)` reaches no record outside them, which stays a `404`. An action's own `authorize`, a [record page's](record-pages.md) own `policy`, the `visible_for` and `editable_for` abilities of fields, and the abilities of discussions, shared saved views, the activity log and AI access run as their code is written.

### Grants that a roles table keeps

A roles plugin answers from its own tables through this hook, and relates them to your user by its key, never by its type. Spatie's permission schema, which [`spatie-laravel-permission`](https://crates.io/crates/spatie-laravel-permission) ports to Laravel for Rust, keys `model_has_roles` by the user model's morph alias and key, and its `PermissionRegistrar::for_model` reads a user's roles from any model that implements `Authenticatable`. The plugin's hook names a permission after the ability, such as `ProductPolicy::update`, and its role editor lists `Panel::abilities`. It adds **Assign roles** to your users resource through [`Panel::resources_with`](list-page.md#add-actions-and-columns-to-every-resource), picking that resource out by its `ResourceIdentity::model`.

## Troubleshooting

A staff reader denied View may be reaching the default `update` check; declare a separate View ability when that suits the resource. A listed record that should be invisible needs a narrower query scope, because per-record abilities don't filter the List page's rows.

A hook that never denies an ability compares a name that the panel doesn't check. Print `Panel::abilities` and compare: a resource's policy goes by the last segment of its `policy = ..` path, a custom page by its type's name, and a check that the list leaves out, such as an action's own `authorize`, never reaches the hook.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Add actions and columns to every resource](list-page.md#add-actions-and-columns-to-every-resource)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Testing: [Test authorization](../testing/authorization.md)
