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

A resource's policy decides which operations each panel user may perform, and its query scope limits the records they can reach. The panel lists every ability that it checks, the policies' and those of its actions, fields, pages and its own, and a hook can answer each of them before the ability does.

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

An action decides who runs it with its own `Authorize`, and fields use `VisibleFor` and `EditableFor` ([Control who sees and changes a field](../forms/field-authorization.md)). `Table.ReadOnlyFor` removes the actions and the selection for matching users and refuses their action requests. A record page's `VisibleFor` and `SubmitFor` decide who opens it and who saves it, beside the resource's `View` and `Update`. `FormLockedFunc` refuses a form's saves with a reason, beside the page's own authorization. Each of these is a check that the panel lists and that a hook answers, as the next sections show.

Creating a record through a relationship select checks the related resource's policy, rules and write path. Test these entry points with the same denied persona as the resource page.

## List the abilities that the panel checks

`Panel.Abilities(ctx)` lists every ability that the panel checks, once for each thing that it guards, for a screen of what each role may do or an audit of a release. It lists the panel's own first, then each resource's, then each page's, your plugins' among them:

| Subject | Its abilities |
|---|---|
| The panel, `AbilitySubjectPanel` | The access that `NewPanel` takes, the `RequiredFor` of its second factor, `ActivityLogPage`, each navigation and user menu item's `VisibleFor` and its action's `Authorize`, each render hook's `VisibleFor`, the widgets that `Panel.Widgets` adds, and the assistant's `VisibleFor`, `ShareScreensFor` and its widgets' |
| A resource, `AbilitySubjectResource` | Its policy's `view_any`, `create`, `view` when `View` is set, `update` and `delete`, `restore` and `force_delete` when it soft-deletes, `export` and `import` when it exports or imports, whether its policy sets `Export` and `Import` or not, `reorder` for a reorderable table, and each of `share_views`, `view_activity`, `discuss`, `moderate_discussion` and `revoke_ai_access` that its policy sets; then its record pages' `VisibleFor` and `SubmitFor`, each action's own `Authorize`, and each `VisibleFor`, `EditableFor` and `ReadOnlyFor` of its form, table, infolist, modals, widgets and relation managers |
| A page, `AbilitySubjectPage` | A schema page's access, `SubmitFor` and `ModerateDiscussionFor`, a custom page's `Authorize` and its handlers', and a dashboard's `VisibleFor`, with their forms', actions' and widgets' |

An ability's name is `Owner::method`, the same rule that the Rust edition follows, which [the shared cases](https://github.com/halogenhq/halogen/blob/main/conformance/vectors/ability-names.json) hold both editions to. A resource's policy goes by the type whose method its `ViewAny` is, or else by its model, so the products' `Update` is `ProductPolicy::update` whichever function decides it. An action's own `Authorize` goes by the action's type, as `MarkAsShipped::authorize`. Any other ability goes by the function that you pass: a function of a package by its package, so `VisibleFor(policies.ViewProductCost)` checks `policies::view_product_cost`, and a method value by its type, so a `CatalogPolicy` value's `ViewCost` is `CatalogPolicy::view_cost`. The type is written as its words in upper camel case, with an initialism as one word, so `APIKeyPolicy` is `ApiKeyPolicy`, and the method in snake case. A schema page's `AccessAbility` names its access in place of its function's name, as a plugin whose access is a generic function does.

This report lists each ability under its subject's label, with what it allows a member of the team:

::include[../../../go/examples/shop/docs/resources/authorization/admin/access.go#resources/authorization/3]{meta='title="admin/access.go"'}

Each `halogen.PanelAbility` has a `Subject`, a `Slug`, the slug that the panel serves the resource or the page at, empty for the panel and its home dashboard, and a `Label` in the request's locale, which a permissions editor groups by: the panel's brand name, a resource's plural model label or a page's title. Its `PolicyAbility` holds the `Name` and `TakesRecord`, whether only a record tells what it allows. `Panel.Allows` checks one for a user as the panel checks it, the hooks below included, and answers `nil` for an ability that takes a record, such as `update`. Run it on the panel that the application registered, which knows its resources' exports, imports and reorderable tables once it boots.

Two resources of one model in a panel share their abilities' names, as do two models, or two functions, of the same name from two packages.

## Answer before the policies

`Panel.AuthorizeFunc` runs a hook before each check that `Abilities` lists, as Laravel's `Gate::before` does. The hook receives the context, the user and the `PolicyAbility`, and returns a pointer to `true` to allow it, to `false` to deny it, or `nil` to let the ability decide:

::include[../../../go/examples/shop/docs/resources/authorization/admin/panel.go#resources/authorization/4]{meta='title="admin/panel.go"'}

A team member whose address isn't verified loses **New product**, **Edit** and **Delete** on the products, and a request sent anyway answers `403`. Every other check falls through to its ability. The hooks run in the order they were added, yours and your plugins', and the first answer decides. A guest skips them, as Laravel for Go denies a guest before an ability runs. A request that only reads asks them once about each ability of a user that takes no record.

Every kind of check takes the hooks alike: a hook that denies `policies::view_product_cost` hides the cost column, one that denies `MarkAsShipped::authorize` refuses the run, and one that allows a custom page's `ReportsPage::authorize` opens the page.

A hook answers in the ability's place and nowhere else. The query scope and the tenant still bound every record, so an answer of `true` reaches no record outside them, which stays a `404`. An ability that a store's policy leaves out never reaches the hook, so no answer opens it.

:::warning
An ability passed as a function literal, such as `VisibleFor(func() auth.Ability[models.User] { ... })`, has no name that a role could hold. The panel neither lists it nor asks the hooks about it, so it runs as written whatever a roles plugin grants. Declare the ability as a function or a method to let the hooks answer it.
:::

### Grants that a roles table keeps

A roles plugin answers from its own tables through this hook, and relates them to your user by its key, `AuthIdentifier`, never by its type. The plugin's hook names a permission after the ability, such as `ProductPolicy::update`, and its role editor lists `Panel.Abilities` grouped by their labels. It adds **Assign roles** to your users resource through [`Panel.ResourcesFunc`](list-page.md#add-actions-and-columns-to-every-resource), whose function receives each of the panel's resources as a `halogen.PanelResource` and picks that resource out by its slug in `resource.Labels().Slug`.

## Troubleshooting

A staff reader denied View may be reaching the default `Update` check; set a separate `View` ability when that suits the resource. A listed record that should be invisible needs a narrower [query scope](scoping.md), because per-record abilities don't filter the List page's rows.

A hook that never denies an ability compares a name that the panel doesn't check. Print `Panel.Abilities` and compare: a resource's ability goes by its policy's type or its model's, an action's by its type, and any other by the function or the method that you passed. A check missing from the list was given as a function literal.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Scope the records a user sees](scoping.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
