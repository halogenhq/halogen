---
title: Introduction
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

A resource gives your team a set of pages for managing records. Suppose a customer calls to correct their email address. :rust[Your team can find them by name and check how many orders they've placed.]:go[Your team can find them by name and check how many orders they've placed.]:php[Your team can find them by name and check which country they live in.]

The :rust[`table`]:go[`Table`]:php[`table`] method defines what appears in the list, and the :rust[`form`]:go[`Form`]:php[`form`] method defines what your team may enter:

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/2]{meta='title="src/admin/resources/customers.rs" preview="A Customers list with a search box and sortable Name, Country and Orders columns."'}

::include[../../go/examples/shop/docs/resources/index/admin/customers.go#resources/index/2]{meta='title="admin/customers.go"'}

:::rust
The table shows the number of orders beside each customer. The form asks for the customer's name, email address and country. Changing an email address leaves the customer's orders alone.
:::

:::go
The table shows the number of orders beside each customer. The form asks for the customer's name, email address and country. Changing an email address leaves the customer's orders alone.
:::

:::php
::include[../../php/examples/shop/docs/app/Resources/CustomerResource.php#resources/index/create-a-resource-3]{meta='title="app/Admin/CustomerResource.php"'}

The table shows when each customer joined. The form asks for their name, email address, phone number and country. Changing an email address leaves the customer's orders alone.
:::

:::rust
The `#[halogen::resource]` attribute declares `CustomerResource` for you. Set `model` to the model's type and `policy` to its [policy](../users/policies.md). The `user` argument defaults to `crate::models::User`. Put the methods Halogen calls in `ResourceHooks` and your own methods in a separate `impl`.

Each field takes a column such as `Customer::email`. The compiler checks that the field accepts the column's type.
:::

:::go
Call `halogen.For` once with the type of user who signs in to your panel. Pass the model to `NewResource` and its [policy](../users/policies.md) to `Policy`.

Halogen passes an instance of the model to your form and table functions. Use pointers to its fields, such as `&c.Email`. Halogen matches each pointer to a column when the panel boots.
:::

:::php
Set `$model` to the class of the model. Laravel finds its [policy](../users/policies.md) as it does elsewhere in your application, so a `Customer` has an `App\Policies\CustomerPolicy`.

Halogen passes your form and table the columns of the model. Take each one as a property, such as `$customer->email`. The `@extends` line tells PHPStan and your editor which model it is. They then report a column that doesn't exist, or a field that doesn't accept its type.
:::

:::rust
If another system keeps the records, you may use a [record store](custom-data-sources.md) instead of a model.
:::

:::go
If another system keeps the records, you may use a [record store](custom-data-sources.md) instead of a model.
:::

## Generating a resource

If you already have a model, Halogen can write the resource for you. Run your migrations, then run this command in your application directory:

:::rust
```sh
laravel make:halogen-resource Customer --generate
```

With `--generate` (`-G`), Halogen reads the model and its database table. It chooses fields, columns and filters, and writes [relation managers](managing-relationships.md) for the collections it recognizes. Without this option, you start with an empty form and an empty table.
:::

:::go
```sh
laravel make:halogen-resource Customer --generate
```

With `--generate` (`-G`), Halogen reads the model and its database table. It chooses fields, columns and filters, and writes [relation managers](managing-relationships.md) for the collections it recognizes. Without this option, you start with an empty form and a table that only shows the ID.
:::

:::php
```sh
php artisan make:halogen-resource Customer
```

Halogen reads the model and its database table, and chooses the fields, the columns and the filters. If it leaves a column out, it tells you why. Then [add the resource to your panel](#registering-the-resource).
:::

:::rust
Halogen follows the modules in `src/lib.rs`. If your model lives elsewhere, pass its file with `--path`. You may also give the model's name with `--model` or answer the prompt.

Review the generated tests along with the resource. Use `--force` (`-F`) only if you want to overwrite the files.
:::

:::go
Give the name of a model in the `models` package. By default, the command writes the resource in `admin`. You may choose another package with `--dir`.
:::

:::php
By default, the command writes the resource in `app/Admin`, for the `admin` panel. You may name another panel with `--panel`. Use `--force` only if you want to overwrite the file.
:::

:::rust
To generate a resource for each model that doesn't have one, leave out the model name:

```sh
laravel make:halogen-resource --all --generate
```

For a single model, you may choose how to identify each record. For example, if customers often share a name, use their email address:

```sh
laravel make:halogen-resource Customer --generate --record-title-attribute email
```

Add `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, `--simple` opens it [in a modal](listing-records.md#simple-resources).
:::

:::go
To generate a resource for each model that doesn't have one, leave out the model name:

```sh
laravel make:halogen-resource --all --generate
```

For a single model, you may choose how to identify each record. For example, if customers often share a name, use their email address:

```sh
laravel make:halogen-resource Customer --generate --record-title-attribute email
```

Add `--view` to give [viewing a record](viewing-records.md) its own policy check. If the form is short, `--simple` opens it [in a modal](listing-records.md#simple-resources).
:::

:::php
If the table has a `name` or a `title`, the resource shows it as the [title of each record](labels-and-urls.md#name-individual-records).
:::

:::rust
If the model already has a policy without a `view` method, the command prints one for you to add.
:::

### Reviewing the policy

:::rust
If the model has no policy, the command writes one that lets everyone in your panel manage every record. It only has the abilities that a resource always needs, and `view` with `--view`. Decide [who may do what](../users/policies.md), and add an optional ability such as `replicate`, before you deploy.
:::

:::go
If the model has no policy, the command writes one that lets everyone in your panel manage every record. It only has the abilities that a resource always needs, and `view` with `--view`. Decide [who may do what](../users/policies.md), and add an optional ability such as `Replicate`, before you deploy.
:::

:::php
If the model has no policy, the command writes one that refuses everything. Nobody sees the resource until you decide [who may do what](../users/policies.md).
:::

### Reviewing the form and table

Decide which values your team may read and which they may change. Leave private values out of the table and form. Check the required fields, length limits and unique values against the rules of your store.

:::rust
For example, the customer resource may also let your team change a phone number and review orders:

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/create-a-resource-3]{meta='title="src/admin/resources/customers.rs"'}
:::

:::go
For example, the customer resource may also let your team change a phone number and review orders:

::include[../../go/examples/shop/docs/resources/index/create-a-resource/admin/customers.go#resources/index/create-a-resource-3]{meta='title="admin/customers.go"'}
:::

## Registering the resource

Use the :rust[`resource`]:go[`Resources`]:php[`resources`] method to add the resource to your [panel](../panels/index.md):

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/create-a-resource-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/index/create-a-resource/admin/panel.go#resources/index/create-a-resource-4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Resources/AdminPanelProvider.php#resources/index/create-a-resource-4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Sign in as someone who may list customers and open `/admin/customers`. The [resource query](../users/authorization.md) limits the records your team can reach. The policy decides what each user may do with them.

## Choosing what each page shows

Halogen sends the [schema and values](../getting-started/how-it-works.md) for each page to the same renderer. You may change the table or form in one place and see the result wherever the resource uses it.

- On the [list](listing-records.md), your team can search, sort and act on several records together.
- [Create](creating-records.md) and [Edit](editing-records.md) share a form.:rust[ [View](viewing-records.md) shows it read-only unless you supply an infolist.]:go[ [View](viewing-records.md) shows it read-only unless you supply an infolist.]:php[ View shows it read-only.]
- :rust[You may check a change with a [lifecycle hook](lifecycle-hooks.md), [restore a deleted record](deleting-records.md) or see who changed it in the [activity log](activity-log.md).]:go[You may check a change with a [lifecycle hook](lifecycle-hooks.md), [restore a deleted record](deleting-records.md) or see who changed it in the [activity log](activity-log.md).]:php[You may check a change with a [lifecycle hook](lifecycle-hooks.md) or [restore a deleted record](deleting-records.md).]

:::rust
If your team needs another way to find a record, add [global search](global-search.md) or a [lens](lenses.md). You may also give a task its own [record page](record-pages.md) or [import and export records](exporting.md).
:::

:::go
If your team needs another way to find a record, add [global search](global-search.md) or a [lens](lenses.md). You may also give a task its own [record page](record-pages.md) or [import and export records](exporting.md).
:::

:::php
If your team needs another way to find a record, add a [lens](lenses.md). You may also give a task its own [record page](record-pages.md) or [import and export records](exporting.md).
:::

### Leaving out pages

:::rust
Suppose your team adds and replaces photos on the product form. A [record store](custom-data-sources.md) can list those files and let an admin delete unused photos.

Use `without_create_page` and `without_edit_page` to leave out the two forms. If the list shows everything your team needs, you may leave out View with `without_view_page` too:

::include[../../rust/examples/shop/docs/resources-data/src/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs"'}

A resource with its own model takes the same three options. Without an edit page, a row of the list opens the View page, and an [editable column](../tables/editable-columns.md) still saves. Without a View page, the policy's `view` still decides who sees a record's private files and its other pages.
:::

:::go
Suppose your team adds and replaces photos on the product form. A [record store](custom-data-sources.md) can list those files and let an admin delete unused photos.

Use `WithoutCreatePage` and `WithoutEditPage` to leave out the two forms. If the list shows everything your team needs, you may leave out View with `WithoutViewPage` too:

::include[../../go/examples/shop/docs/resources/record-stores/admin/photos.go#resources/record-stores/2]{meta='title="admin/photos.go"'}

A resource with its own model takes the same three options. Without an edit page, a row of the list opens the View page, and an [editable column](../tables/editable-columns.md) still saves. Without a View page, the policy's `View` still decides who sees a record's private files and its other pages.
:::

:::php
Suppose orders only come from your store. Return `false` from `hasCreatePage` on the resource to leave out the Create page and its buttons.

A resource has a View page once its policy has a `view` method. If the list shows everything your team needs, leave the method out. The Edit page always exists, and the policy's `update` decides who may open it.
:::

If you list actions yourself, leave out those that open a missing page. :rust[The panel doesn't start with one.]:go[The panel doesn't start with one.]:php[The panel's test fails with one.]

## Available methods

These methods define your first resource.:rust[ See [resource methods](../reference/resource-methods.md) for the full list of settings.]:go[ See [resource methods](../reference/resource-methods.md) for the full list of settings.]

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Model | `#[halogen::resource(model = …)]` | `NewResource` | `$model` | Choose the records to manage. |
| Access | `policy`, `user` | `Policy`, `For` | The model's policy | Choose the policy and the panel's user type. |
| List | `table` | `Table` | `table` | Define the table. |
| Fields | `form` | `Form` | `form` | Define the form for creating and editing records. |
| Registration | `resource` | `Resources` | `resources` | Add the resource to a panel. |
| Pages | `without_create_page`, `without_edit_page`, `without_view_page` | `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | `hasCreatePage` | Leave out a page. |
