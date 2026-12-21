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

Let the staff browse the catalog while only admins change it. A [policy](../concepts/authorization.md) decides which operations a user may perform, and a [query scope](scoping.md) decides which rows they reach.

## Declare operation abilities

Shop's products policy lets the whole team list the products. Its other three functions return `keepsCatalog`, so the staff get one reason for each refusal:

::include[../../../go/examples/shop/docs/resources/authorization/policies/products.go#resources/authorization/1]{meta='title="policies/products.go"'}

The [resource](../../resources/index.md) takes a `halogen.Policy` whose fields hold these functions: `Policy(halogen.Policy[models.Product, models.User]{ViewAny: policies.ViewAnyProducts, ...})`. Each is Laravel Go's `auth.Ability[U]`, a function of the request's context and the user that returns `nil` to allow or an error to refuse. `auth.Deny` gives the user a reason, and `auth.Allow(bool)` turns a condition into an answer.

A policy without `ViewAny`, `Create`, `Update` or `Delete` stops the boot, so no operation is open by omission:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its policy leaves out Delete: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in
```

A resource over a [record store](../../resources/record-stores.md) needs `ViewAny`, then only the abilities that its pages and its Delete action call: `Create` for its create page, `Update` for its edit page and for its View page while `View` is unset, and `Delete` for a Delete action. Nobody has an ability that such a policy leaves out. The list drops it from what each user may do with each record. An action that `Panel.ResourcesFunc` adds stays off the rows when it asks for that ability, as it asks for `Update` unless its `Ability` names another, and a request for it answers `404`.

## Match abilities to requests

| Policy field | Where Halogen checks it |
|---|---|
| `ViewAny()` | The navigation, the List page and its requests |
| `Create()` | Opening and submitting Create, in a modal too |
| `Update(record)` | Opening and submitting Edit, and View while `View` is unset |
| `View(record)` | View, once it is set |
| `Delete(record)` | A single deletion, and each record of a bulk deletion |
| `Restore(record)`, `ForceDelete(record)` | Recovery and permanent deletion, which a resource with soft deletes requires |
| `Export()` | The export, after `ViewAny`. Unset, every user whom `ViewAny` allows has it. |
| `Import()` | The import. Unset, it is `Create`, or `ViewAny` for an import that only updates records. |
| `Reorder()` | Putting the records of a reorderable table in order |

A [relation manager](../../resources/relation-managers.md)'s export and import ask the policy of its records' resource, with the same stand-ins. An order's items manager that exports asks `OrderItemPolicy::export`, whether or not the order items resource exports.

Halogen leaves out the controls of a denied operation. A direct visit to a denied page answers `403`, and a refused write keeps the input and shows the reason. A record outside the query scope or the tenant answers `404`, whatever the policy says.

## Add user-dependent validation

`RulesFunc` covers a user who may edit an order but not choose every status. It takes a function that returns a pointer to the probe's field, and a function of the context and the record that returns Laravel Go's validation rules. Here the staff get a field error when they submit `Cancelled`, and an admin gets no extra rule:

::include[../../../go/examples/shop/docs/resources/authorization/admin/orders.go#resources/authorization/2]{meta='title="admin/orders.go"'}

The record is `nil` on Create. The rules run beside the select's own and report field errors. Rules of a column that no field of the form writes stop the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its RulesFunc checks the sku column, which no field of its form writes: add a field of the column to the form, or remove the rules
```

A value that the server supplies belongs in a `Hidden` field's `FillOnCreateFunc`.

## Cover related operation paths

A field checks its `VisibleFor` and `EditableFor`, as [field authorization](../forms/field-authorization.md) shows. `Table.ReadOnlyFor` takes selection and actions away from the users that it matches, and refuses their action requests. `FormLockedFunc` stops a form's saves with a reason.

A custom action checks its own `Authorize`, and a [record page](../../resources/record-pages.md) its `VisibleFor` and `SubmitFor`, beside the resource's `View` and `Update`. A relationship select that creates a record goes through the related resource's policy, rules and write path. Test each route as a user who lacks access.

## List the abilities that the panel checks

`Panel.Abilities(ctx)` lists every named ability that the panel checks, once for each part of the panel that it guards: the panel itself, a resource or a page. The panel's own come first, then each resource's, then each page's, the plugins' among them:

| Guards | Abilities |
|---|---|
| The panel, `AbilitySubjectPanel` | Its access, `ActivityLogPage`, its second factor providers' actions' `Authorize`, the `VisibleFor` of its navigation items, user menu items, render hooks, widgets and assistant, with the assistant's `ShareScreensFor`, and its own actions' `Authorize` |
| A resource, `AbilitySubjectResource` | The policy's abilities that its pages call, its export, import and reorder, and the optional ones that the policy sets, such as `ShareViews` and `RevokeAIAccess`. Then its record pages' `VisibleFor` and `SubmitFor`, each action's own `Authorize`, the abilities that its fields, layouts, columns, entries, widgets, URL actions and relation managers take with a `For` setter, except a table's `ReadOnlyFor`, and its relation managers' export and import, by the names of their records' policy |
| A page, `AbilitySubjectPage` | A [schema page](../../panels/pages.md#schema-pages)'s access, `SubmitFor` and `ModerateDiscussionFor`, a [custom page](../../panels/pages.md#custom-pages)'s `Authorize` and its handlers', a dashboard's `VisibleFor`, and its actions' and fields' abilities |

A second factor's providers are those that `Panel.MultiFactorAuthenticationProvider` adds, such as a plugin's codes by text message, whose **Turn off** action is listed in the order that the panel takes its providers and each provider its actions.

An ability's name is `Owner::method`, declared once, with the ability:

| Ability | Named by | Name |
|---|---|---|
| A resource's policy | The `halogen.Policy`'s `Owner`, or else the model's type name followed by `Policy` | `ProductPolicy::update` |
| An action's own `Authorize` | Its type's name, without type arguments | `MarkAsShipped::authorize` |
| A custom page's or a page handler's `Authorize` | Its type's name | `ReportsPage::authorize` |
| An ability that `NewPanel`, `NewPage` or a `For` setter takes | `ability.New`, or `ability.NewRecord` for one over a record | `ProductPolicy::view_cost` |

A type's name reads as its words in upper camel case, an initialism as one word, so an `APIKey` model's policy is `ApiKeyPolicy`. `ability.New` takes the owner, the method and the check, a function of the context and the user, and returns a policy function that every setter takes. Here a product's cost shows to the users whom `ViewCost` allows, and a role can grant it:

::include[../../../go/examples/shop/docs/resources/authorization/admin/products.go#resources/authorization/named-ability]{meta='title="admin/products.go"'}

Your code calls a declared ability as it calls a policy's function: `auth.Authorize(ctx, ViewCost())`. A policy function passed as it is, such as `VisibleFor(policies.ViewProductCost)`, or a function literal, runs as written with no name. The report leaves it out, the hooks never see it and no role grants it, so a permissions editor shows named abilities alone. A schema page's `AccessAbility` names a plain access function in its place, as a plugin whose access is generic does. The built-in actions, such as `NewDeleteAction`, ask the resource's policy and add no name of their own.

The owner is an ASCII letter, then ASCII letters, digits and underscores, and the method is in snake case. One declared ability passed in several places, such as `ViewCost` on a field and a column, is one ability, listed once for each part that it guards. Declare it once, as a package's variable or a plugin's field. A relation manager's export is listed the same way: `OrderItemPolicy::export` under the orders resource that holds the manager, and under the order items resource when that resource exports too. The panel refuses to boot over a malformed name, and over two declarations of one name, such as two calls of `ability.New("ProductPolicy", "view_cost", ...)`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: its ability "ProductPolicy", "viewCost" names nothing: the method isn't in snake case: declare an owner of an ASCII letter, then ASCII letters, digits and underscores, and a method in snake case, as ability.New("PostPolicy", "view_fee", ..)
```

Resources share a policy on purpose when each one's `halogen.Policy` sets the same `Owner`. Its abilities stay one name each, listed under each resource, so a role that holds `ProductPolicy::update` holds it on every one, and a resource's `Clone` shares its policy too. A name that a policy takes from its model is that policy's alone. The boot stops when another resource's policy, or an ability that `ability.New` declares, has it too, such as a plugin's resource over a `Tag` model beside your own, since one grant would cover both. An `Owner` on your own policy renames its abilities:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: its tags and labels resources' policies both go by TagPolicy, which the tags resource's takes from its model: give each policy an Owner of its own, or both the same Owner to share their grants
```

`AccessReport` prints each ability with the label of what it guards:

::include[../../../go/examples/shop/docs/resources/authorization/admin/access.go#resources/authorization/3]{meta='title="admin/access.go"'}

Each `halogen.PanelAbility` has a `Subject`; a `Slug`, the one that the panel serves the resource or the page at, empty for the panel and its home dashboard; and a `Label` in the user's language: the panel's brand name, a resource's plural label such as "products", or a page's title. A role editor groups the abilities by that label. Its `PolicyAbility` holds the `Name` and `TakesRecord`.

`Panel.Allows` answers what a member gets of an ability that takes the user alone, as the panel checks it, the hooks below included. An ability that takes a record, such as `update`, answers `nil`, since the report has no record. Run it on the panel that the application registered, which knows its resources' and relation managers' exports, imports and reorderable tables once it boots.

## Answer before the policies

`Panel.AuthorizeFunc` runs a hook before each check that `Abilities` lists, as Laravel's `Gate::before` does. The hook receives the context, the user and the `PolicyAbility`, and returns a pointer to `true` to allow the ability, to `false` to deny it, or `nil` to let the ability decide:

::include[../../../go/examples/shop/docs/resources/authorization/admin/panel.go#resources/authorization/4]{meta='title="admin/panel.go"'}

An unverified user loses the controls that create, edit and delete products, and their direct requests answer `403`. For every other check the hook returns `nil`, which leaves the decision to the next hook or to the ability.

Your hooks and the plugins' run in the order that they were added, and the first answer decides. A guest skips the hooks, as Laravel Go denies a guest before an ability runs. A denial of `ReportsPage::authorize` hides the page and blocks its handlers and header actions too. A request that only reads asks the hooks once about each ability of a user, so a navigation item's `VisibleFor(policies.CreateProduct)`, declared as `ProductPolicy::create`, and the resource's own `Create` get one answer.

The hooks answer each ability that the report lists, and nothing else, so declare a check with `ability.New` when a role editor should decide it. They can't widen a tenant's or a resource's query scope: a record outside the scope stays a `404`. An ability that a store's policy leaves out never reaches them, so no answer opens it.

A check that restricts the user, the second factor's [`RequiredFor`](../users-and-access/mfa.md) and a table's `ReadOnlyFor`, is its policy's alone, so no hook or role lifts it, even when `ability.New` declares its function.

In a panel with tenants, the panel checks its access rule before it identifies the tenant, and a page outside a tenant, such as the one that registers a tenant, has none. `tenancy.ID` and `tenancy.Key` report false there, so a hook that keeps its answers by tenant returns `nil` and leaves those checks to their policies. The rest run under a tenant: the pages, the HTTP API and the MCP server's tools, whose panel URL answers `403`.

### Grants that a roles table keeps

A role editor lists `Panel.Abilities` and stores grants under each ability's `Name`, such as `ProductPolicy::update`. The name is the text that you declared, so it holds across releases of Go and Halogen, and Rust gives the same declaration the same name, as [the shared cases](https://github.com/halogenhq/halogen/blob/main/conformance/vectors/ability-names.json) check. The hook resolves the user's roles by the user's key, `AuthIdentifier`, never by its type.

An **Assign roles** action on the users resource alone goes in [`Panel.ResourcesFunc`](../../resources/pages.md#extend-several-lists), whose function receives each of the panel's resources as a `halogen.PanelResource`. The users resource is the one whose slug, in `resource.Labels().Slug`, is theirs.

## Troubleshooting

If the staff list products but can't open one, View falls back to `Update`: set a `View` ability of its own for the readers. If they list too many rows, narrow the [query scope](scoping.md).

If a hook misses a check, look for its name in the access report. A check that the report leaves out, such as a policy function passed without `ability.New`, never reaches a hook.

If the panel refuses to boot over two abilities of one name, rename one owner, or declare the ability once and pass the same variable in both places.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Scope the records a user sees](scoping.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
