---
title: Authorize a resource
description: Authorize resource operations with policies, name and list every ability that the panel checks, answer them before the policies, and handle denials.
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

Let staff browse the catalog while only admins change it. A [policy](../concepts/authorization.md) decides which operations a user can perform. A [query scope](scoping.md) decides which rows they can reach.

## Declare operation abilities

Shop's products policy lets the whole team list the products. The other three functions return `keepsCatalog`, so staff get the same reason for each refusal:

::include[../../../go/examples/shop/docs/resources/authorization/policies/products.go#resources/authorization/1]{meta='title="policies/products.go"'}

Give the [resource](index.md) a `halogen.Policy` whose fields hold these functions, as `Policy(halogen.Policy[models.Product, models.User]{ViewAny: policies.ViewAnyProducts, ...})`. An ability is Laravel for Go's `auth.Ability[U]`, a function of the request's context and the user that returns `nil` to allow, or an error. `auth.Deny` gives the user a reason, and `auth.Allow(bool)` turns a condition into an answer. A policy that leaves out `ViewAny`, `Create`, `Update` or `Delete` stops the boot, so that no operation is open by omission:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its policy leaves out Delete: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in
```

A resource over a [record store](record-stores.md) needs `ViewAny`, and then only the abilities that its pages and its Delete action call: `Create` for its create page, `Update` for its edit page and for its View page when `View` is unset, and `Delete` for a Delete action. An ability that such a policy leaves out is one that nobody has. The list leaves it out of what each user may do with each record, an action that `Panel.ResourcesFunc` adds stays off the rows when it asks for that ability, as it asks for `Update` unless its `Ability` names another, and a request for it answers `404`.

## Match abilities to requests

| Policy field | Where Halogen checks it |
|---|---|
| `ViewAny()` | Navigation, the List page and its requests |
| `Create()` | Opening and submitting Create, modals included |
| `Update(record)` | Opening and submitting Edit, and View when `View` is unset |
| `View(record)` | View, when it is set |
| `Delete(record)` | A single deletion and each record of a bulk deletion |
| `Restore(record)`, `ForceDelete(record)` | Recovery and permanent deletion, which a resource with soft deletes requires |
| `Export()` | The export, after `ViewAny`. Every user whom `ViewAny` allows has it when it is unset. |
| `Import()` | The import. Defaults to `Create`, or to `ViewAny` for an import that only updates records. |
| `Reorder()` | Putting the records of a reorderable table in order |

Halogen leaves out the controls of denied operations. A direct visit to a denied page answers `403`. A refused write keeps the input and shows the reason. A record outside the query scope or the tenant answers `404`, even when the policy would allow it.

## Add user-dependent validation

Use `RulesFunc` when a user may edit an order but can't choose every status. It takes a function that returns a pointer to the field of the probe, and a function of the context and the record that returns Laravel for Go's validation rules. Here staff get a field error when they submit `Cancelled`, and admins get no extra rule:

::include[../../../go/examples/shop/docs/resources/authorization/admin/orders.go#resources/authorization/2]{meta='title="admin/orders.go"'}

The record is `nil` on Create. The rules run beside the select's own and report field errors. Rules for a column that no field of the form writes stop the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its RulesFunc checks the sku column, which no field of its form writes: add a field of the column to the form, or remove the rules
```

Use a `Hidden` field's `FillOnCreateFunc` for a value that the server supplies.

## Cover related operation paths

Fields check `VisibleFor` and `EditableFor`, as [field authorization](../forms/field-authorization.md) shows. `Table.ReadOnlyFor` removes selection and actions for the users it matches, and refuses their action requests. `FormLockedFunc` stops a form's saves with a reason.

A custom action checks its own `Authorize`, and a [record page](record-pages.md) its `VisibleFor` and `SubmitFor`, beside the resource's `View` and `Update`. A relationship select that creates a record uses the related resource's policy, rules and write path. Test each route with a user who lacks access.

## List the abilities that the panel checks

Build a role report from `Panel.Abilities(ctx)`. It lists every named ability that the panel checks, once for each part of the panel that it guards: the panel itself, a resource or a page. The panel's own come first, then each resource's, then each page's, plugins' included:

| Guards | Abilities |
|---|---|
| The panel, `AbilitySubjectPanel` | Its access, `ActivityLogPage`, the `VisibleFor` of its navigation items, user menu items, render hooks, widgets and assistant, with the assistant's `ShareScreensFor`, and its own actions' `Authorize` |
| A resource, `AbilitySubjectResource` | The policy's abilities that its pages call, its export, import and reorder, and the optional ones that the policy sets, such as `ShareViews` and `RevokeAIAccess`. Then its record pages' `VisibleFor` and `SubmitFor`, each action's own `Authorize`, and the abilities that its fields, layouts, columns, entries, widgets, URL actions and relation managers take with a `For` setter, except a table's `ReadOnlyFor` |
| A page, `AbilitySubjectPage` | A [schema page](../pages/schema-pages.md)'s access, `SubmitFor` and `ModerateDiscussionFor`, a [custom page](../pages/custom-pages.md)'s `Authorize` and its handlers', a dashboard's `VisibleFor`, and its actions' and fields' abilities |

An ability's name is `Owner::method`, and you declare it once, with the ability:

| Ability | Named by | Name |
|---|---|---|
| A resource's policy | The `halogen.Policy`'s `Owner`, or else the model's type name followed by `Policy` | `ProductPolicy::update` |
| An action's own `Authorize` | Its type's name, without type arguments | `MarkAsShipped::authorize` |
| A custom page's or a page handler's `Authorize` | Its type's name | `ReportsPage::authorize` |
| An ability that `NewPanel`, `NewPage` or a `For` setter takes | `ability.New`, or `ability.NewRecord` for one over a record | `ProductPolicy::view_cost` |

A type's name is written as its words in upper camel case, with an initialism as one word, so an `APIKey` model's policy is `ApiKeyPolicy`. `ability.New` takes the owner, the method and the check, a function of the context and the user, and returns a policy function that every setter takes. Here a product's cost shows to the users whom `ViewCost` allows, and a role can grant it:

::include[../../../go/examples/shop/docs/resources/authorization/admin/products.go#resources/authorization/named-ability]{meta='title="admin/products.go"'}

Code calls a declared ability as it calls a policy's function: `auth.Authorize(ctx, ViewCost())`. A policy function passed as it is, such as `VisibleFor(policies.ViewProductCost)`, or a function literal, runs as written but has no name. The report leaves it out, the hooks never see it, and no role can grant it, so a permissions editor shows only named abilities. A schema page's `AccessAbility` names a plain access function in its place, as a plugin does whose access is generic. The built-in actions, such as `NewDeleteAction`, ask the resource's policy and add no name of their own.

The owner is an ASCII letter, then ASCII letters, digits and underscores, and the method is in snake case. One declared ability passed in several places, such as `ViewCost` on a field and a column, is one ability, listed once for each part that it guards. Declare it once, as a package's variable or a plugin's field. The panel refuses to boot over a malformed name, and over two declarations of one name, such as two calls of `ability.New("ProductPolicy", "view_cost", ...)`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: its ability "ProductPolicy", "viewCost" names nothing: the method isn't in snake case: declare an owner of an ASCII letter, then ASCII letters, digits and underscores, and a method in snake case, as ability.New("PostPolicy", "view_fee", ..)
```

To share a policy across resources on purpose, give each resource's `halogen.Policy` the same `Owner`. Its abilities stay one name each, listed under each resource, so a role that holds `ProductPolicy::update` gets it on every one, and a resource's `Clone` shares its policy too. A name that a policy takes from its model is that policy's alone: the boot stops when another resource's policy, or an ability that `ability.New` declares, has it too, such as a plugin's resource over a `Tag` model beside your own, since one role grant would cover both. Set `Owner` on your own policy, which renames its abilities:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: its tags and labels resources' policies both go by TagPolicy, which the tags resource's takes from its model: give each policy an Owner of its own, or both the same Owner to share their grants
```

`AccessReport` prints each ability with the label of what it guards:

::include[../../../go/examples/shop/docs/resources/authorization/admin/access.go#resources/authorization/3]{meta='title="admin/access.go"'}

Each `halogen.PanelAbility` has a `Subject`, a `Slug`, the one that the panel serves the resource or the page at and empty for the panel and its home dashboard, and a `Label` in the user's language: the panel's brand name, a resource's plural label such as "products", or a page's title. A role editor groups abilities by that label. Its `PolicyAbility` holds the `Name` and `TakesRecord`. `Panel.Allows` answers what the member's role gets of an ability that takes the user alone, as the panel would check it, the hooks below included. An ability that takes a record, such as `update`, answers `nil`, since the report has no record. Run it on the panel that the application registered, which knows its resources' exports, imports and reorderable tables once it boots.

## Answer before the policies

`Panel.AuthorizeFunc` runs a hook before each check that `Abilities` lists, as Laravel's `Gate::before` does. The hook receives the context, the user and the `PolicyAbility`, and returns a pointer to `true` to allow it, to `false` to deny it, or `nil` to let the ability decide:

::include[../../../go/examples/shop/docs/resources/authorization/admin/panel.go#resources/authorization/4]{meta='title="admin/panel.go"'}

An unverified user loses the controls that create, edit and delete products, and their direct requests answer `403`. For every other check the hook returns `nil`, which leaves the decision to the next hook or the ability itself.

Your hooks and plugins' hooks run in the order they were added. The first answer decides. Guests skip the hooks, as Laravel for Go denies a guest before an ability runs. A denial of `ReportsPage::authorize` hides the page and blocks its handlers and header actions too. A request that only reads asks the hooks once about each ability of a user, so a navigation item's `VisibleFor(policies.CreateProduct)`, declared as `ProductPolicy::create`, and the resource's own `Create` get one answer.

The hooks answer every ability that the report lists, and nothing else. Declare a check with `ability.New` when a role editor should decide it. The hooks can't widen a tenant's or a resource's query scope, and a record outside the scope stays a `404`. An ability that a store's policy leaves out never reaches the hooks, so no answer opens it.

A check that restricts the user, the second factor's [`RequiredFor`](../users-and-access/mfa.md) and a table's `ReadOnlyFor`, is its policy's alone, so no hook or role lifts it, even when `ability.New` declares its function.

### Grants that a roles table keeps

A role editor can list `Panel.Abilities` and store grants under each ability's `Name`, such as `ProductPolicy::update`. The name is the text that you declared, so it stays the same across releases of Go and Halogen, and the Rust edition gives the same declaration the same name, as [the shared cases](https://github.com/halogenhq/halogen/blob/main/conformance/vectors/ability-names.json) check. Resolve the user's roles by the user's key, `AuthIdentifier`, in the hook, never by its type.

To put **Assign roles** on the users resource alone, add it in [`Panel.ResourcesFunc`](list-page.md#add-actions-and-columns-to-every-resource), whose function receives each of the panel's resources as a `halogen.PanelResource`. Pick that resource out by its slug, in `resource.Labels().Slug`.

## Troubleshooting

If staff can list products but can't open one, check whether View falls back to `Update`. Set a separate `View` ability for readers. If staff can list too many rows, narrow the [query scope](scoping.md).

If a hook misses a check, look for its name in the access report. A check that the report leaves out, such as a policy function passed without `ability.New`, never reaches the hook.

If the panel refuses to boot over two abilities of one name, rename one owner, or declare the ability once and pass the same variable in both places.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Scope the records a user sees](scoping.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
