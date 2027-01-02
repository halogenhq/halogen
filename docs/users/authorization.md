---
title: Authorization
description: Decide what each user may do, which records they may reach, and which fields they may see or change.
---

## Introduction

Once a user is in your panel, you decide what they may do there. Each resource has a policy, with one method for each operation. In this example, everyone may list the products, and only an admin may change them:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/1]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/policies/products.go#users-and-access/authorization/1]{meta='title="policies/products.go"'}

::include[../../php/examples/shop/docs/app/Policies/ProductPolicy.php#users-and-access/authorization/1]{meta='title="app/Policies/ProductPolicy.php"'}

:rust[You pass the policy to the resource, with `policy = ProductPolicy`.]:go[You pass the policy to the resource, with the `Policy` method.]:php[Laravel finds the policy by the name of the model, so you don't have to register it.] Halogen then hides the buttons that a user may not press. It asks the policy again on the server, so sending the request by hand is refused too.

The answer may change while a user is working. If they lose the right to edit while a form is open, the save fails.

A policy is one of three tools, and you may use them together:

- A **policy** decides what a user may do with a record.
- A **scope** decides which records exist for them at all.
- A **field rule** decides which values they see, and which they may change.

To choose who may open the panel in the first place, read about [panel access](index.md). For every question that a policy may answer, read the [policies page](policies.md).

## Writing a policy

### Checking the record

Some answers depend on the record. :rust[For example, an order may only ship while it is still open.]:go[For example, an order may only ship while it is still open.]:php[For example, an order may only change while it is still open.] The policy receives the order, so you may look at it:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/authorization-1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/order-policy/admin/orders.go#users-and-access/authorization/authorization-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#users-and-access/authorization/authorization-1]{meta='title="app/Policies/OrderPolicy.php"'}

:::rust
The last method, `ship`, isn't one that Halogen knows. You call it from the `authorize` method of the [action](../actions/index.md) that ships the order.
:::

:::go
`ShipOrder` isn't part of the policy, as Halogen doesn't know it. You call it from the `Authorize` method of the [action](../actions/index.md) that ships the order.
:::

When a user selects several records, such as ten orders to delete, Halogen checks each one. If your policy queries the database, it does so once for each record.

### Explaining a refusal

You may answer with a plain yes or no. To tell the user why, answer with :rust[`Access::deny`]:go[`auth.Deny`]:php[`Response::deny`] and a sentence, as in the examples above. The user reads it when they try.

How the answer looks depends on the request:

| The user | Gets |
|---|---|
| Opens a page | An error page with your sentence and the status `403`. |
| Saves a create or an edit form | A redirect back to the form, with your sentence in a toast. They keep what they typed. |
| Runs an action, such as **Delete** | An error page with your sentence and the status `403`. If the action [changes the row right away](../actions/results-and-undo.md#optimistic), the page stays open, the row goes back and a toast shows your sentence. |
| Sends a request to the [HTTP API](../ai-and-api/http-api.md) | A `403` with your sentence in `detail`. |

So a test of a refused save checks for a redirect, and that nothing changed in the database. To get the error page for a save too, [turn the toasts off](../panels/index.md#errors).

If the user shouldn't know that the record exists, use :rust[`Access::deny_as_not_found`]:go[`auth.DenyAsNotFound`]:php[`Response::denyAsNotFound`]. A `404` then takes the place of the `403`, and a refused save says that the record is gone. Nobody reads your sentence.

While `APP_DEBUG` is on, the error page of a resource also names the method to check, such as :rust[`OrderPolicy::view_any`]:go[`OrderPolicy::view_any`]:php[`OrderPolicy::viewAny()`]. A rule of the whole panel may have refused before the method ran. With `APP_DEBUG=false`, the browser gets no name.

:::rust
A policy method may be async, and it may return a `bool`, an `Access`, or a `Result` of either.
:::

:::go
An ability returns `nil` to allow. For a plain yes or no, use `auth.Allow` with a condition. If a query fails, return its error.
:::

:::php
A policy method returns a `bool` or a `Response`, as in the rest of your application. A guest is refused, and so is every operation that the policy has no method for.
:::

## Limiting the records a user reaches [#scoping]

### Changing the query [#reachable-records]

Sometimes a user shouldn't see a record at all. You may narrow the resource's query using the :rust[`query`]:go[`QueryFunc`]:php[`query`] method. In this example, archived products only exist for the admins:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/scoping-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/scoping/admin/products.go#users-and-access/authorization/scoping-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Authorization/ProductResource.php#users-and-access/authorization/scoping-1]{meta='title="app/Admin/ProductResource.php"'}

:::go
A function that needs the query alone goes to `Scope`, as in `Scope(models.Published)`. If you use both, both apply. When `QueryFunc` returns an error, the request fails with it.
:::

::::php
The query starts with the global scopes of your model. If one of them hides records from your site that your team should see, lift it here:

::include[../../php/examples/shop/docs/app/Authorization/EveryProduct/ProductResource.php#users-and-access/authorization/scoping-1]{meta='title="app/Admin/ProductResource.php"'}

A column of a related record still follows the scopes of the related model.

:::warning
Name the scope that you lift. `withoutGlobalScopes` removes all of them, and one may keep the records of your customers apart.
:::
::::

The list, the search, every page of a record and every save start from this query. If a user opens the address of a record outside it, they get a `404`.

A filter or a tab isn't a scope. It only helps a user find records, and they may remove it.

The scope also applies to selects. If another form picks a product, it only offers the products that the user may reach. Halogen checks this again on save, so sending the ID of another product is refused. For this to work, register the product resource in the same panel.

### Using the scope in your own code [#reuse-the-scope-in-your-own-code]

If you count or report on records yourself, start from the resource's :rust[`scoped_query`]:go[`ScopedQuery`]:php[`scopedQuery`] method. A query on the model would also count the records that the user can't see:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/scoping-2]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/scoping/admin/stock.go#users-and-access/authorization/scoping-2]{meta='title="admin/stock.go"'}

::include[../../php/examples/shop/docs/app/Authorization/Stock.php#users-and-access/authorization/scoping-2]{meta='title="app/Reports/Stock.php"'}

:::rust
Some functions receive no user, such as the one that searches a select on the server. In a request of the panel, `halogen::user::<User>().await?` returns the user who made it.

If your code is generic and knows the model alone, call `scoped_query::<Product>(&user)?` on the panel that `halogen::panel` returns.
:::

If the resource belongs to a [tenant](tenancy.md), call this method inside the tenant's pages. It then only returns that tenant's records.

This query ignores what the user searched or filtered on the list. In a widget, you may use :rust[`Context::scope`]:go[`Context.Scope`]:php[`Context::scope`] for the scope and :rust[`table_query`]:go[`TableQuery`]:php[`tableQuery`] for the list's filters, as the [widgets page](../widgets/index.md) shows.

## Limiting the fields [#field-authorization]

### Hiding a field

A user may read a customer without seeing their phone number. :rust[You may hide a field from some users using the `visible_for` method:]:go[You may hide a field from some users using the `VisibleFor` method:]:php[You may hide a field from some users by passing one of the policy's abilities to `visibleFor`:]

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/authorization-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/order-policy/admin/customers.go#users-and-access/authorization/authorization-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Authorization/CustomerResource.php#users-and-access/authorization/authorization-2]{meta='title="app/Admin/CustomerResource.php"'}

::include[../../php/examples/shop/docs/app/Policies/CustomerPolicy.php#users-and-access/authorization/authorization-2]{meta='title="app/Policies/CustomerPolicy.php"'}

The value never leaves the server, so the user can't find it in the page's source either. If the phone number is also a column of the table or an entry of the View page, call the same method there.

:::warning
Other ways of hiding a field only change how the page looks. A column that disappears on a phone, or a field that depends on [another field](../forms/conditional-fields.md), still sends its value.
:::

### Making a field read-only

If a user may see a value but not change it, use the :rust[`editable_for`]:go[`EditableFor`]:php[`editableFor`] method. In this example, the staff see the status, and don't see the shipping date:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-1]{meta='title="src/admin/resources/orders.rs" preview="An order form as the staff see it: a Number field, a locked Status field, and no shipping date."'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/orders.go#users-and-access/authorization/field-authorization-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Authorization/OrderResource.php#users-and-access/authorization/field-authorization-1]{meta='title="app/Admin/OrderResource.php"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#users-and-access/authorization/field-authorization-1]{meta='title="app/Policies/OrderPolicy.php"'}

If a request changes a field that the user may not change, Halogen ignores that value. It isn't validated or saved, and on the Create page the field's default isn't saved either. This stays so if you call :rust[`dehydrated_when_hidden`]:go[`DehydratedWhenHidden`]:php[`dehydratedWhenHidden`] on the field.

### Hiding several fields

You may put the fields in a section, and call :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] once on the section:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/shipment.go#users-and-access/authorization/field-authorization-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Authorization/Shipment/OrderResource.php#users-and-access/authorization/field-authorization-3]{meta='title="app/Admin/OrderResource.php"'}

If the others may read the section but not change it, [lock it](../forms/layout.md#locking-a-layout) for them instead.

### Setting a value on the server

Some values shouldn't come from the browser, such as the time an order was placed. :rust[The `Hidden::fill_on_create` method sets the value as the record is created:]:go[The `FillOnCreateFunc` method of a hidden field sets the value as the record is created:]:php[The resource's `mutateBeforeCreate` [hook](../resources/lifecycle-hooks.md) sets the value as the record is created:]

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/field-authorization-4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/field-authorization/admin/placement.go#users-and-access/authorization/field-authorization-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Authorization/OrderResource.php#users-and-access/authorization/field-authorization-4]{meta='title="app/Admin/OrderResource.php"'}

### Locking a whole form or table

To stop edits to some records, such as delivered orders, use the resource's :rust[`form_locked`]:go[`FormLockedFunc`]:php[`formLocked`] method. It returns the reason, or :rust[`None`]:go[an empty string]:php[`null`] to leave the form open. :rust[The page on [editing records](../resources/editing-records.md) shows an example.]:go[The page on [editing records](../resources/editing-records.md) shows an example.]:php[The page on [conditional fields](../forms/conditional-fields.md#locking-the-whole-form) shows an example.] Saving a locked record gets a `409`. Your policy still decides who may delete it or run its actions.

To let some users read a table without its actions, use the table's :rust[`read_only_for`]:go[`ReadOnlyFor`]:php[`readOnlyFor`] method. The rows then have no checkboxes or buttons, and running one of the actions gets a `403`. An action that the View or Edit page also offers still runs. The [table layout page](../tables/layout.md) shows an example.

## Validating by user [#add-user-dependent-validation]

A user may be allowed to edit an order, but not to choose every status. :rust[You may add rules that depend on the user with the resource's `rules` method.]:go[You may add rules that depend on the user with the resource's `RulesFunc` method.]:php[Pass a closure that looks at the user to the field's `rules` method.] In this example, only an admin may cancel an order:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/2]{meta='title="src/admin/resources/orders.rs" preview="A Status select with Cancelled chosen, and an error below it saying that the selected status is invalid."'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/orders.go#users-and-access/authorization/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Authorization/Cancelling/OrderResource.php#users-and-access/authorization/2]{meta='title="app/Admin/OrderResource.php"'}

:rust[These rules run after the field's own rules. The method also receives the saved order, or `None` on the Create page. If a rule names a field that isn't in the form, the panel fails to boot.]:go[These rules run after the field's own rules. The method also receives the saved order, or `nil` on the Create page. If a rule names a field that isn't in the form, the panel fails to boot.]:php[This is a Laravel closure rule. To use the same rule in several forms, write a [rule](../forms/validation.md) object and pass that.]

## Reading and granting abilities [#list-the-abilities-that-the-panel-checks]

You may let an admin choose what each role may do, instead of writing it in the code. For this, each check has a name, such as `ProductPolicy::update`. You save the names that a role has, and answer from them.

### Naming a check

The checks of a policy already have names. :rust[A check of your own needs one too, such as who may see a cost. Name it with the `ability!` macro:]:go[A check of your own needs one too, such as who may see a cost. Name it with `ability.New`. If it needs the record, use `ability.NewRecord`, and pass it where a record is known, such as the `VisibleFor` method of a [record page](../resources/record-pages.md):]:php[A check of your own has one too, as it is a method of the policy. In this example, only the users whom `ProductPolicy::view_cost` allows see the cost:]

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/named-ability]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/products.go#users-and-access/authorization/named-ability]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Authorization/Named/ProductResource.php#users-and-access/authorization/named-ability]{meta='title="app/Admin/ProductResource.php"'}

A name has two parts, `Owner::method`. The owner starts with a letter and has only letters, digits and underscores. The method is in snake case. If a name breaks these rules, :rust[the panel fails to boot]:go[the panel fails to boot]:php[the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on].

:::php
The owner is the policy's class without its namespace, and `viewCost` becomes `view_cost`. An ability that you define with `Gate::define` has `Gate` as its owner, so `open-admin` is `Gate::open_admin`.

Some checks only have a name if the policy has the method. For example, the panel asks `viewAny` who may export, unless the policy has an `export` method. Add the method to let a role decide it.
:::

:::rust
The macro takes the last two parts of the path. A function or a closure that you pass without it has no name, so a role can't grant it. The `policy` of a page gets its name from its path too, so write both parts, as in `StorePolicy::create`. On a custom page, its handlers and a dashboard, set the `OWNER` constant. An action already has a name, such as `MarkAsShipped::authorize`.
:::

:::go
A plain function has no name, so a role can't grant it. A policy's owner is the model's name followed by `Policy`, and you may set another with the `Owner` field. A page with a form takes the name of the ability that you pass to it. If you pass a plain function, or want another name, call `AccessAbility` on the page. An action already has a name, such as `MarkAsShipped::authorize`. Actions of one generic type share that name, so give each its own with `AbilityOwner` in its definition.
:::

Two different checks can't share a name. If they do, :rust[the panel fails to boot]:go[the panel fails to boot]:php[the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on]. The message says which ones.

### Listing the names

To build the page where an admin edits a role, you need every name. The :rust[panel's `abilities`]:go[panel's `Abilities`]:php[`PanelAbilities` class's `all`] method lists them, and :rust[`allows`]:go[`Allows`]:php[`allows`] says what a user may do. This example writes one line for each:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/3]{meta='title="src/admin/access.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/access.go#users-and-access/authorization/3]{meta='title="admin/access.go"'}

::include[../../php/examples/shop/docs/app/Authorization/AccessReport.php#users-and-access/authorization/3]{meta='title="app/Admin/AccessReport.php"'}

If a check needs a record, :rust[`allows`]:go[`Allows`]:php[`allows`] can't answer it and returns :rust[`None`]:go[`nil`]:php[`null`]. It does the same for a check that this panel doesn't know.

Each item also says where it belongs: the panel, a resource or a page. Use :rust[`subject()`]:go[`Subject` and `Slug`]:php[`subject` and `slug`] to find what it protects, and :rust[`label()`]:go[`Label`]:php[`label`] to show its translated label. :rust[The `ability()` method returns the check itself, with its `name()`, `owner()` and `method()`. Its `takes_record()` says]:go[`Name` is the name to save, and `TakesRecord` says]:php[Its `ability` is the check itself, with its `name`, `owner` and `method`. Its `takesRecord` says] whether the check needs a record.

Save the name, not the label. A label changes with the user's language.

### Answering before the policies

To answer from the roles that you saved, use the panel's :rust[`authorize_with`]:go[`AuthorizeFunc`]:php[`authorizeUsing`] method. Your function runs before the policy. In this example, a user with an unverified email address may not change the products:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/admin/panel.go#users-and-access/authorization/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Authorization/Verified/AdminPanelProvider.php#users-and-access/authorization/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Return :rust[`Some(true)`]:go[a pointer to `true`]:php[`true`] to allow, :rust[`Some(false)`]:go[a pointer to `false`]:php[`false`] to refuse, and :rust[`None`]:go[`nil`]:php[`null`] to leave the answer to the policy. You may add several functions. They run in order, and the first one that answers wins.

:::rust
To look for one check, you may also compare it with `PolicyAbility::new("ProductPolicy", "create")`. Use `PolicyAbility::of_record` for a check that takes a record, such as `update`.
:::

:::php
Laravel's `Gate::before` still works. It runs for your whole application, while this function only runs for the checks of one panel.
:::

:::warning
Your function doesn't receive the record. If you allow an operation here, the policy can't refuse it for one record. Leave the answer to the policy when the record matters.
:::

Your function doesn't run everywhere:

- It doesn't change which records a user reaches.
- It doesn't run for guests, for a table's :rust[`read_only_for`]:go[`ReadOnlyFor`]:php[`readOnlyFor`], or for [required second factors](multi-factor-authentication.md).
- In a panel with tenants, it may run before a tenant is chosen, so check :rust[`tenancy::id()`]:go[`tenancy.ID`]:php[the `CurrentTenant` class's `get`] first.

If you write this as a plugin, you may add a button that edits a user's role to the application's users resource, using :rust[`resources_with`]:go[`ResourcesFunc`]:php[`resourcesUsing`]. It runs for every resource, so find the right one by :rust[its `slug()`, or by comparing its `model()` with `TypeId::of::<User>()`]:go[the slug in its `Labels()`]:php[comparing its `model()` with your `User` class]. The [plugins page](../plugins/build-a-plugin.md) shows how.

## Using Spatie's roles and permissions [#roles-and-permissions]

The [Permissions plugin](https://halogenhq.dev/plugins/permissions) saves roles in the tables of Spatie's laravel-permission. It adds a page where an admin chooses the abilities of each role, and gives a user their roles on your users resource.

:::php
You may also use [Spatie's package](https://spatie.be/docs/laravel-permission) without the plugin. Your policies then ask for a permission, as in `return $user->can('edit products');`. The panel asks the policy, so it follows the roles that you already have. The rule that opens the panel may do the same, as in `$user->can('open the admin panel')`.

Don't give a permission the name of a policy's method, such as `update`. The package answers before your policies, so a user with that permission could update every kind of record.

If you turned on the package's `teams`, it only finds the roles of the current team. Choose the team in the rule that opens the panel, which runs before your policies. Call `setPermissionsTeamId($user->current_team_id)` there, before you ask for a permission. In a panel with [tenants](tenancy.md), take the plugin, which makes the tenant the team.
:::

## Opening pages to guests [#guest-access]

By default, a visitor has to log in. You may let anyone read some resources using the panel's :rust[`guest_access`]:go[`GuestAccess`]:php[`guestAccess`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/guest-access-panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/guest-access/admin/panel.go#users-and-access/authorization/guest-access-panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Authorization/Guests/AdminPanelProvider.php#users-and-access/authorization/guest-access-panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

This opens nothing yet. Each resource stays closed until its policy accepts a user who may be missing:

::include[../../rust/examples/shop/docs/users-and-access/src/authorization.rs#users-and-access/authorization/guest-access-1]{meta='title="src/admin/resources/catalog.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/guest-access/admin/catalog.go#users-and-access/authorization/guest-access-1]{meta='title="admin/catalog.go"'}

::include[../../php/examples/shop/docs/app/Authorization/Guests/ProductPolicy.php#users-and-access/authorization/guest-access-1]{meta='title="app/Policies/ProductPolicy.php"'}

::include[../../php/examples/shop/docs/app/Authorization/Guests/CatalogResource.php#users-and-access/authorization/guest-access-1]{meta='title="app/Admin/CatalogResource.php"'}

:::rust
Take `Option<&User>` in `view_any` and `view`. A method that takes `&User` refuses a guest. The `query` method also receives `None` for a guest, and `halogen::reaches_nothing(query)` returns a query without records.
:::

:::go
Use `GuestViewAny` and `GuestView`, with an `auth.GuestAbility`. A plain `auth.Ability` refuses a guest. The ability and `QueryFunc` both receive a `nil` user for a guest.
:::

:::php
Take a `?User` in `viewAny` and `view`. A method that takes a `User` refuses a guest, as in the rest of Laravel. In `query`, `Auth::user()` is `null` for a guest, so choose the records that anyone may read.
:::

A guest may only open the list and the View page. If the resource has no infolist, the View page shows its form, so check every field in it. Guests don't get actions, saved views, widgets, or filters on a relationship. The dashboard and every change still need a login.

:::rust
A `query_with` on a tab, a filter or a select needs a user, so it leaves a guest no records. A select then shows a guest no label for the chosen record. Use `scope` for what everyone may see.
:::

:::go
Except on a resource, a `QueryFunc` needs a user, so on a tab, a filter or a select it leaves a guest no records. A select then shows a guest no label for the chosen record. Use `Scope` for what everyone may see.
:::

A panel with [tenants](tenancy.md) can't have guests, as a guest belongs to no tenant.

Test what a guest may open, and that the other pages stay closed:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/authorization.rs#users-and-access/authorization/guest-access-3]{meta='title="tests/catalog.rs"'}

::include[../../go/examples/shop/docs/users-and-access/authorization/guest-access/tests/catalog_test.go#users-and-access/authorization/guest-access-3]{meta='title="tests/catalog_test.go"'}

::include[../../php/examples/shop/tests/Samples/CatalogTest.php#users-and-access/authorization/guest-access-3]{meta='title="tests/Feature/CatalogTest.php"'}

## Available methods

These belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Answer first | `authorize_with` | `AuthorizeFunc` | `authorizeUsing` | Answer before the policies, such as from roles. |
| Names | `ability!` | `ability.New`, `ability.NewRecord`, `AccessAbility` | The policy's method | Name a check of your own. |
| List | `abilities`, `allows` | `Abilities`, `Allows` | `PanelAbilities` | List the checks, and ask one for a user. |
| Guests | `guest_access` | `GuestAccess` | `guestAccess` | Let resources open to people without an account. |

These belong to a resource:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Policy | `policy` | `Policy` | The model's policy | Decide what each user may do. |
| Records | `query` | `Scope`, `QueryFunc` | `query` | Choose the records that a user reaches. |
| Your own query | `scoped_query` | `ScopedQuery` | `scopedQuery` | Start a query from the records that a user reaches. |
| Rules | `rules` | `RulesFunc` | A field's `rules` | Add validation that depends on the user. |
| Lock | `form_locked` | `FormLockedFunc` | `formLocked` | Stop changes to some records. |

These belong to fields, columns, entries and tables:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Hidden | `visible_for` | `VisibleFor` | `visibleFor` | Leave the value out for some users. |
| Read-only | `editable_for` | `EditableFor` | `editableFor` | Show a field that some users can't change. |
| Set on the server | `Hidden::fill_on_create` | `FillOnCreateFunc` | `mutateBeforeCreate` | Set a value as the record is created. |
| Read-only table | `read_only_for` | `ReadOnlyFor` | `readOnlyFor` | Remove a table's actions for some users. |
| Parts of a list | `visible_for` | `VisibleFor` | `visibleFor` | Hide a [filter](../tables/filters.md#visible-for), a [tab](../tables/tabs-and-saved-views.md#visible-for) or a [lens](../resources/lenses.md#visible-for) from some users. |
