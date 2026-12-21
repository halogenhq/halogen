---
title: Manage customers
description: Give the team a searchable contact list with unique email addresses and reserve customer deletion for admins.
type: tutorial
related:
  - forms/text-input
  - forms/validation
  - tutorial/orders
prerequisites:
  - tutorial/roles
---

Give Sam a way to correct a phone number when a customer calls. The contacts you enter in this chapter have a name, an email address and a country. You'll connect them to orders in the next chapter.

![Shop's orders list with the customer beside each order number.](../../../art/orders-light.webp)

## Before you start

Finish [Decide who does what](roles.md). Keep both catalog resources and their policies. Customers have their own rules for who can change a record.

## Customers have a model and contact storage

Run `laravel make:migration create_customers_table`. Keep the generated filename and registration. Replace the function, keeping the imports for `context` and `go.laravel.com/schema`.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/customers/1]{meta='title="database/migrations/create_customers_table.go"'}

The table requires unique email addresses. The indexes support the list's name sort and the dashboard's signup counts. Add the model in package `models` and its factory in `factories`.

::include[../../../go/examples/shop/docs/tutorial/customers/models/customer.go#tutorial/customers/2]{meta='title="models/customer.go"'}

::include[../../../go/examples/shop/database/factories/customer.go#tutorial/customers/2]{meta='title="database/factories/customer.go"'}

Add the customer abilities beside the catalog policies. Both roles can add and edit contacts. Only an admin can delete one.

::include[../../../go/examples/shop/policies/policies.go#tutorial/customers/2]{meta='title="policies/policies.go"'}

```shell
laravel migrate
go build ./...
```

## The team has a customer form and list

Create the resource in package `admin`. The [text inputs](../../forms/text-input.md) check the format and uniqueness of each email and limit the optional phone number to 32 characters.

::include[../../../go/examples/shop/docs/tutorial/admin/customers.go#tutorial/customers/3]{meta='title="admin/customers.go"'}

The list shows the email below the name. You can search by name and sort by name, country or the date the customer joined.

## Customers appear under Sales

In `Panel`, insert the Sales group and contact registration before the Catalog group. That puts Sales first in the sidebar. The time setting will let the team record orders to the minute.

::include[../../../go/examples/shop/docs/tutorial/admin/chapters_test.go#tutorial/customers/4]{meta='title="admin/panel.go"'}

Run `go test ./admin`. Sign in as Sam, open **Customers** and save a name, email and country. Try the same email on a second contact to see the [validation error](../../forms/validation.md).

Find the first contact by name and add a phone number. Sam can save the change. Sign in as Olivia to check that the admin can also delete the contact.

## What you built

- A customer table and a factory for tests.
- A Sales group with a searchable contact list.
- An editable form for both roles and an admin-only delete rule.

## Next

[Connect customers, products and orders](orders.md)
