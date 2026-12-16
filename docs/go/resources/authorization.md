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

Read [Policies and record scopes](../concepts/authorization.md) before attaching the policy to a [resource](index.md).

## Declare operation abilities

Shop lets staff read the catalog while admins maintain it:

::include[../../../go/examples/shop/docs/resources/authorization/policies/products.go#resources/authorization/1]{meta='title="policies/products.go"'}

Give the resource a `halogen.Policy` whose fields hold these functions, as `Policy(halogen.Policy[models.Product, models.User]{ViewAny: policies.ViewAnyProducts, ...})`. An ability is Laravel for Go's `auth.Ability[U]`, a function of the request's context and the user that returns `nil` to allow, or an error. `auth.Deny` gives the panel user a reason, and `auth.Allow(bool)` turns a condition into an answer. A policy that leaves out `ViewAny`, `Create`, `Update` or `Delete` stops the boot, so that no operation is open by omission:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its policy leaves out Delete: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in
```

A resource over a [record store](record-stores.md) needs `ViewAny`, and then only the abilities that its pages and its Delete action call: `Create` for its create page, `Update` for its edit page and for its View page when `View` is unset, and `Delete` for a Delete action. An ability that such a policy leaves out is one that nobody has. The list leaves it out of what each user may do with each record, an action that `Panel.ResourcesFunc` adds stays off the rows when it asks for that ability, as it asks for `Update` unless its `Ability` names another, and a request for it answers `404`.

## Match abilities to requests

| Policy field | Guards |
|---|---|
| `ViewAny()` | The navigation item, the List page and the list's requests. |
| `Create()` | The create page or modal, and its save. |
| `Update(record)` | The edit page and its save, and the View page unless `View` is set. |
| `View(record)` | The View page when it is set. |
| `Delete(record)` | Deleting one record, and each record of a bulk delete. |
| `Restore(record)`, `ForceDelete(record)` | Recovering a soft-deleted record and deleting it for good. |
| `Export()` | Exports, after `ViewAny`; optional. |
| `Import()` | Imports; without it, `Create`, or `ViewAny` for an import that only updates. |
| `Reorder()` | Putting the records of a reorderable table in order. |

A denied ability removes its controls. A denied page opened directly answers `403`. A refused write keeps the input and shows its reason. A record outside the resource's or the tenant's scope answers `404`, and no policy grants access past those bounds.

## Add user-dependent validation

Use `RulesFunc` for values whose validity depends on the acting user or the stored record. It takes a function that returns a pointer to the field of the probe, and a function of the context and the record that returns Laravel for Go's validation rules:

::include[../../../go/examples/shop/docs/resources/authorization/admin/orders.go#resources/authorization/2]{meta='title="admin/orders.go"'}

The record is `nil` on Create. The rules run beside the field's own rules and report field errors. Rules for a column that no field of the form writes stop the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its RulesFunc checks the sku column, which no field of its form writes: add a field of the column to the form, or remove the rules
```

Use a `Hidden` field's `FillOnCreateFunc` for a value that the server supplies.

## Cover related operation paths

Custom actions authorize themselves, and fields use `VisibleFor` and `EditableFor` ([Control who sees and changes a field](../forms/field-authorization.md)). `Table.ReadOnlyFor` removes the actions and the selection for matching users and refuses their action requests. `FormLockedFunc` refuses a form's saves with a reason, beside the page's own authorization.

Creating a record through a relationship select checks the related resource's policy, rules and write path. Test these entry points with the same denied persona as the resource page.

## List the abilities that the panel checks

`Panel.Abilities` lists every ability that the panel's policies and pages decide, for a screen of what each role may do or an audit of a release. For each resource it lists the abilities that its policy sets among those that the resource's pages, writes and built-in actions call: `view_any`, `create`, `view` when `View` is set, `update`, `delete`, `restore` and `force_delete` for a resource that soft-deletes, `export` and `import` for one that exports or imports, and `reorder` for a reorderable table. A store's resource whose policy leaves out an ability has no entry for it. For each [schema page](../pages/schema-pages.md) it lists its access, named by its title, such as `Settings::authorize`, or by the name that the page's `AccessAbility` gives, and for each [custom page](../pages/custom-pages.md) its own `Authorize`, named by its component, such as `ReportsPage::authorize`. Your plugins' resources and pages are among them.

This report lists each ability with what it allows a member of the team:

::include[../../../go/examples/shop/docs/resources/authorization/admin/access.go#resources/authorization/3]{meta='title="admin/access.go"'}

Each `halogen.PanelAbility` has a `Subject`, the slug that the panel serves the resource or the page at, `Page`, whether it guards a page, and its `PolicyAbility`: a `Name` such as `ProductPolicy::update`, the resource's model followed by `Policy` and the ability, and `TakesRecord`, whether only a record tells what it allows. `Panel.Allows` checks one for a user as the panel's pages check it, the hooks below included. It answers `nil` for an ability that takes a record, such as `update`. Run it on the panel that the application registered, which knows its resources' exports, imports and reorderable tables once it boots.

A resource's abilities are told apart by the model's type name, so two resources of one model in a panel share their abilities' names, as do two models of the same name from two packages.

## Answer before the policies

`Panel.AuthorizeFunc` runs a hook before each check that `Abilities` lists, as Laravel's `Gate::before` does. The hook receives the context, the user and the `PolicyAbility`, and returns a pointer to `true` to allow it, to `false` to deny it, or `nil` to let the policy decide:

::include[../../../go/examples/shop/docs/resources/authorization/admin/panel.go#resources/authorization/4]{meta='title="admin/panel.go"'}

A team member whose address isn't verified loses **New product**, **Edit** and **Delete** on the products, and a request sent anyway answers `403`. Every other check falls through to its policy. The hooks run in the order they were added, yours and your plugins', and the first answer decides. A guest skips them, as Laravel for Go denies a guest before an ability runs.

A custom page's `Authorize` goes through the hooks as a policy ability does, and so does a schema page's access: a hook that denies `ReportsPage::authorize` refuses the page as its own `Authorize` would.

A hook answers in its policy's place and nowhere else. The query scope and the tenant still bound every record, so an answer of `true` reaches no record outside them, which stays a `404`. An ability that a store's policy leaves out never reaches the hook, so no answer opens it. An action's own `Authorize` and a setter's ability, such as a field's `VisibleFor`, run as they are written.

### Grants that a roles table keeps

A roles plugin answers from its own tables through this hook, and relates them to your user by its key, `AuthIdentifier`, never by its type. The plugin's hook names a permission after the ability, such as `ProductPolicy::update`, and its role editor lists `Panel.Abilities`. It adds **Assign roles** to your users resource through [`Panel.ResourcesFunc`](list-page.md#add-actions-and-columns-to-every-resource), whose function receives each of the panel's resources as a `halogen.PanelResource` and picks that resource out by its slug in `resource.Labels().Slug`.

## Troubleshooting

A staff reader denied View may be reaching the default `Update` check; set a separate `View` ability when that suits the resource. A listed record that should be invisible needs a narrower [query scope](scoping.md), because per-record abilities don't filter the List page's rows.

A hook that never denies an ability compares a name that the panel doesn't check. Print `Panel.Abilities` and compare: a resource's ability goes by its model's type name, a schema page by its title or its `AccessAbility`, a custom page by its component, and a check that the list leaves out, such as an action's own `Authorize`, never reaches the hook.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Scope the records a user sees](scoping.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
