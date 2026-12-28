---
title: Resources
description: Give your team a table and a form for managing the records of a model.
type: explanation
related:
  - resources/listing-records
  - resources/creating-records
  - resources/labels-and-urls
  - users/authorization
  - reference/resource-methods
filament: Resource
api:
  rust: halogen::ResourceHooks
  go: halogenhq.dev/halogen.Resource
---

A resource gives your team pages to list, create, edit and delete the records of a model. :rust[Your team can find them by name and check how many orders they've placed.]:go[Your team can find them by name and check how many orders they've placed.]:php[Your team can find them by name and check which country they live in.]

The :rust[`table`]:go[`Table`]:php[`table`] method lists the columns your team sees. The :rust[`form`]:go[`Form`]:php[`form`] method lists the fields they fill in:

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/2]{meta='title="src/admin/resources/customers.rs" preview="A Customers list with a search box and sortable Name, Country and Orders columns."'}

::include[../../go/examples/shop/docs/resources/index/admin/customers.go#resources/index/2]{meta='title="admin/customers.go"'}

:::rust
The table shows how many orders each customer has. The form asks for a name, an email address and a country.
:::

:::go
The table shows how many orders each customer has. The form asks for a name, an email address and a country.
:::

:::php
::include[../../php/examples/shop/docs/app/Resources/CustomerResource.php#resources/index/create-a-resource-3]{meta='title="app/Admin/CustomerResource.php"'}

The table shows when each customer joined. The form asks for a name, an email address, a phone number and a country.
:::

:::rust
Pass your model and its [policy](../users/policies.md) to the `#[halogen::resource]` attribute, which declares `CustomerResource` for you. If your panel's users aren't `crate::models::User`, pass their type as `user`. Methods that Halogen calls go in `ResourceHooks`. Put your own methods in a separate `impl`.

Each field takes a column, such as `Customer::email`. The compiler checks that the field can hold the column's type.
:::

:::go
Call `halogen.For` once, with the type of user who signs in to your panel. Pass the model to `NewResource` and its [policy](../users/policies.md) to `Policy`.

Give the form and the table a function each, and pass their names to `Form` and `Table`. Both receive the model. Give each field and column a pointer to one of its fields, such as `&c.Email`. Halogen finds the matching column when the panel boots.
:::

:::php
A `CustomerResource` manages `App\Models\Customer`. If the names don't match, name the model in `$model`, as in `protected string $model = User::class;`. A plugin always does, since its models are its own. Laravel finds the [policy](../users/policies.md) of the model as it does in the rest of your application, so a `Customer` has an `App\Policies\CustomerPolicy`.

Your form and table methods receive the columns of the model. Take each one as a property, such as `$customer->email`. The `@extends` line tells PHPStan which model it is, so it can report a column that doesn't exist or a field that can't hold its type.

Halogen may call these methods once or many times in a request. Only describe the form or table in them, and don't write a record or send an email there.
:::

The key of a model may be a number, a UUID, a ULID or text. [Model Keys and Connections](models.md) has the details, and covers database views too. If your records aren't in your database, you may use a [record store](custom-data-sources.md) instead of a model.

## Generating a resource

If you already have a model, Halogen can write its resource for you. Run your migrations, then run this command in your application directory:

:::rust
```sh
laravel make:halogen-resource Customer
```

Halogen reads the model and its database table to choose the fields, columns and filters. It also writes [relation managers](managing-relationships.md) for the related records it can list. If the database can't be reached, it uses the model alone and tells you what is missing, such as the length of a text.
:::

:::go
```sh
laravel make:halogen-resource Customer
```

Halogen reads the model and its database table to choose the fields, columns and filters. It also writes [relation managers](managing-relationships.md) for the related records it can list. If the database can't be reached, it uses the model alone and tells you what is missing, such as the length of a text.
:::

:::php
```sh
php artisan make:halogen-resource Customer
```

Halogen reads the model and its database table to choose the fields, columns and filters. If it leaves a column out, it tells you why. It also writes [relation managers](managing-relationships.md) for the related records it can list.
:::

:::rust
Halogen looks for your model in the modules of `src/lib.rs`. If it lives elsewhere, pass its file with `--path`. You may also give the model's name with `--model`, or answer the prompt.

The command writes tests too, so review them with the resource. The resource goes in `src/admin`, for the admin panel. You may name another panel with `--panel`, as in `--panel Wholesale`. Files that already exist are only overwritten if you pass `--force` (`-F`).
:::

:::go
Give the name of a model in your `models` package. The command writes tests too, so review them with the resource. The resource goes in the `admin` package. You may choose another one with `--dir`.
:::

:::php
The command writes tests too, so review them with the resource. The resource goes in `app/Admin`, for the `admin` panel. You may name another panel with `--panel`. Files that already exist are only overwritten if you pass `--force`.
:::

:::rust
To generate a resource for every model that doesn't have one, leave out the name and pass `--all`:

```sh
laravel make:halogen-resource --all
```

Halogen names each record by its `name` or `title` column. To use another one, such as the email address, pass it with `--record-title-attribute`:

```sh
laravel make:halogen-resource Customer --record-title-attribute email
```

Pass `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, pass `--simple` to open it [in a modal](listing-records.md#simple-resources).
:::

:::go
To generate a resource for every model that doesn't have one, leave out the name and pass `--all`:

```sh
laravel make:halogen-resource --all
```

Halogen names each record by its `name` or `title` column. To use another one, such as the email address, pass it with `--record-title-attribute`:

```sh
laravel make:halogen-resource Customer --record-title-attribute email
```

Pass `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, pass `--simple` to open it [in a modal](listing-records.md#simple-resources).
:::

:::php
To generate a resource for every model in `app/Models` that doesn't have one, leave out the name and pass `--all`. It leaves out the models in a subfolder, so name each of those, as in `Shop/Order`:

```sh
php artisan make:halogen-resource --all
```

If the table has a `name` or a `title` column, the resource uses it as the [title of each record](labels-and-urls.md#name-individual-records). To use another one, such as the email address, pass it with `--record-title-attribute`:

```sh
php artisan make:halogen-resource Customer --record-title-attribute email
```

Pass `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, pass `--simple` to open it [in a modal](listing-records.md#simple-resources).
:::

:::rust
If the model already has a policy without a `view` method, the command prints one for you to add.
:::

:::php
If the model already has a policy without a `view` method, the command asks you to add one.
:::

### Reviewing the policy

:::rust
If the model has no policy, the command writes one and asks who may manage the records:

- **Nobody** is the default. The policy refuses everything, and nobody sees the resource until you decide [who may do what](../users/policies.md). In a script, where nobody can answer, the command writes this one.
- **Everyone who may open the panel** lets your team start at once. Before you deploy, narrow it.

The generated tests need a user who may manage the records. If the policy refuses everyone, they have an `#[ignore]` line. Remove it once you have written the policy.

The policy only has the abilities that every resource needs, plus `view` if you passed `--view`. Add the optional ones you want, such as `replicate`.
:::

:::go
If the model has no policy, the command writes one in the `policies` package and asks who may manage the records:

- **Nobody** is the default. The policy refuses everything, and nobody sees the resource until you decide [who may do what](../users/policies.md). In a script, where nobody can answer, the command writes this one.
- **Everyone who may open the panel** lets your team start at once. Before you deploy, narrow it.

If the package has some of the functions already, the command asks about the others and adds them to the model's file. The generated tests need a user who may manage the records. If the functions refuse everyone, they start with `t.Skip`. Remove it once you have written the policy.

The policy only has the abilities that every resource needs, plus `View` if you passed `--view`. Add the optional ones you want, such as `Replicate`.
:::

:::php
If the model has no policy, the command writes one and asks who may manage the records:

- **Nobody** is the default. The policy refuses everything, and nobody sees the resource until you decide [who may do what](../users/policies.md). With `--no-interaction`, the command writes this one without asking.
- **Everyone who may open the panel** lets your team start at once. Before you deploy, narrow it.

The generated tests need a user who may manage the records. If the policy refuses everyone, they start with `markTestSkipped`. Remove it once you have written the policy.

The policy has the methods of Laravel's own policies, but `view` only if you passed `--view`. Without it, whoever may update a record may view it. Add the optional ones you want, such as `replicate`.
:::

### Reviewing the form and table

Check what the command chose. Remove any value that your team shouldn't see or change. Then compare the required fields, length limits and unique values with your own rules.

:::rust
A generated customer resource may look like this:

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/create-a-resource-3]{meta='title="src/admin/resources/customers.rs"'}
:::

:::go
A generated customer resource may look like this:

::include[../../go/examples/shop/docs/resources/index/create-a-resource/admin/customers.go#resources/index/create-a-resource-3]{meta='title="admin/customers.go"'}
:::

## Registering the resource

:rust[Use the `resource` method to add the resource to your [panel](../panels/index.md):]:go[Use the `Resources` method to add the resource to your [panel](../panels/index.md):]:php[Your [panel](../panels/index.md#adding-pages-to-a-panel) finds every resource in `app/Admin` by itself. To add one from another directory, or to choose which come first in the sidebar, list them with the `resources` method:]

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/create-a-resource-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/index/create-a-resource/admin/panel.go#resources/index/create-a-resource-4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Resources/AdminPanelProvider.php#resources/index/create-a-resource-4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Sign in as someone who may list customers and open `/admin/customers`. The policy decides what each user may do with a customer. To limit which customers they can reach at all, change the [resource query](../users/authorization.md).

## Choosing what each page shows

You declare the form and the table once, and each page uses them:

- On the [list](listing-records.md), your team can search, sort and act on several records together.
- [Create](creating-records.md) and [Edit](editing-records.md) share the form. [View](viewing-records.md) shows it read-only, unless you give it an infolist.
- You may check a change with a [lifecycle hook](lifecycle-hooks.md), [restore a deleted record](deleting-records.md) or see who changed it in the [activity log](activity-log.md).

To help your team find a record in other ways, add [global search](global-search.md) or a [lens](lenses.md). You may also give a task its own [record page](record-pages.md), or [export](exporting.md) and [import](importing.md) records.

### Leaving out pages

Sometimes a resource doesn't need every page. For example, your team adds photos on the product form, so a list of photos only needs to show the files and let an admin delete them.

:rust[Use `without_create_page` and `without_edit_page` to leave out the two forms.]:go[Use `WithoutCreatePage` and `WithoutEditPage` to leave out the two forms.]:php[Return `false` from `hasCreatePage` and `hasEditPage` to leave out the two forms.] If the list already shows everything, you may leave out the View page with :rust[`without_view_page`]:go[`WithoutViewPage`]:php[`hasViewPage`] too:

::include[../../rust/examples/shop/docs/resources-data/src/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/admin/photos.go#resources/record-stores/2]{meta='title="admin/photos.go"'}

::include[../../php/examples/shop/docs/app/Stores/PhotoResource.php#resources/record-stores/2]{meta='title="app/Admin/PhotoResource.php"'}

This resource reads its photos from a [record store](custom-data-sources.md), but a resource with a model takes the same three :rust[options]:go[options]:php[methods].

Without an Edit page, choosing a row opens the View page. An [editable column](../tables/editable-columns.md) still saves. Without a View page, the policy's :rust[`view`]:go[`View`]:php[`view`] ability still decides who may open a record's private files and its other pages.

If you list actions yourself, leave out those that open a missing page. :rust[The panel doesn't start with one.]:go[The panel doesn't start with one.]:php[The panel's test fails with one.]

## Available methods

These methods define your first resource.:rust[ See [resource methods](../reference/resource-methods.md) for the full list of settings.]:go[ See [resource methods](../reference/resource-methods.md) for the full list of settings.]

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Model | `#[halogen::resource(model = …)]` | `NewResource` | `$model` | Choose the records to manage. |
| Access | `policy`, `user` | `Policy`, `For` | The model's policy | Choose the policy and the panel's user type. |
| List | `table` | `Table` | `table` | Define the table. |
| Fields | `form` | `Form` | `form` | Define the form for creating and editing records. |
| Registration | `resource` | `Resources` | `resources`, `discover` | Add the resource to a panel. |
| Pages | `without_create_page`, `without_edit_page`, `without_view_page` | `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | `hasCreatePage`, `hasEditPage`, `hasViewPage` | Leave out a page. |
