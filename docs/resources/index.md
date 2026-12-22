---
title: Resources
description: Give a model a list, forms and a read-only page, then register the resource on your panel.
type: explanation
related:
  - resources/definition
  - resources/pages
  - resources/labels-and-urls
  - users-and-access/authorization
  - test-and-deploy/test-resources
filament: Resource
---

A resource gives your team a place to find, read and change records.

Start with a model when Laravel manages the records. Use a [record store](record-stores.md) when another system owns them. In Shop, the team finds a customer by name, checks the order count and corrects the customer's email address.

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/2]{meta='title="src/admin/resources/customers.rs" preview="A Customers list with a search field and sortable Name, Country and Orders columns over two customers."'}

::include[../../go/examples/shop/docs/resources/index/admin/customers.go#resources/index/2]{meta='title="admin/customers.go"'}

## Create a resource

Start with a migrated model and its [policy](../users-and-access/authorization.md). Run the generator in the application directory.

```sh
laravel make:halogen-resource Customer --generate
```

With `--generate`:rust[ (`-G`)], the command inspects the model and its database table to build :rust[fields, columns and filters]:go[fields and columns]. It also writes relation managers for `has_many` and `belongs_to_many` relationships. Without the flag, you get :rust[an empty form and table]:go[an empty form and a table with a sortable ID column].

:::rust
The command follows modules from `src/lib.rs`. Pass `--path` for a model in another file. You can supply the name with `--model` or answer the prompt. Review the generated tests too. Use `--force` (`-F`) only when you can overwrite the generated files.
:::

:::go
Name a model from the `models` package. The command writes into `admin` unless you choose another package with `--dir`.
:::

Use `--all` without a model to generate missing resources. For one model, `--record-title-attribute email` identifies customers by email. Add `--view` for a separate View ability or `--simple` to create and edit in list modals.

### Review the fields

Decide which columns the team may edit. Remove private values and check the required fields, unique values and length limits against your business rules.

:::go
Review the columns the command skips. Shop adds checkbox lists for newsletters and contact channels, a tag input and a column that displays tags as badges.
:::

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/create-a-resource-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/index/create-a-resource/admin/customers.go#resources/index/create-a-resource-3]{meta='title="admin/customers.go"'}

### Register the resource

Add the resource to your [panel](../panels/index.md) with :rust[`Panel::resource`]:go[`Panel.Resources`]. Sign in as a user who can list customers and open `/admin/customers`.

::include[../../rust/examples/shop/docs/resources/src/index.rs#resources/index/create-a-resource-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/index/create-a-resource/admin/panel.go#resources/index/create-a-resource-4]{meta='title="admin/panel.go"'}

## How the pages fit together

Like Filament, Halogen keeps the form and table on one resource. A change to the form reaches Create, Edit and the read-only View. Give View its own [infolist](../infolists/index.md) when people need different information to read a record.

:::rust
A field takes the model's typed column. The compiler checks whether the field accepts that type.
:::

:::go
Pass a pointer to a field of the model probe. The panel resolves the pointer to a column at boot.
:::

The server sends the [schema](../getting-started/how-it-works.md#schema-and-renderers) and the values each page needs. The same renderer draws every resource. The [scope](../users-and-access/authorization.md) limits which records a request can reach. The policy decides what the user can do with them.

## Guides

- Arrange [resource pages](pages.md) and set [labels and URLs](labels-and-urls.md).
- Work with related records in [relation managers](relation-managers.md) or give a task its own [record page](record-pages.md).
- Find records through [global search](global-search.md) or offer another list through a [lens](lenses.md).
- Change a save with [lifecycle hooks](lifecycle-hooks.md), recover [soft deletes](soft-deletes.md) and inspect the [activity log](activity-log.md).
- Move records through [exports and imports](exports.md) or connect a [record store](record-stores.md).

## Reference

Look up the [resource definition](definition.md) for the settings that apply across pages.
