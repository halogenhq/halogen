---
title: Manage customers
description: Add customer contact records, allow team maintenance and reserve deletion for admins before connecting orders.
type: tutorial
related:
  - forms/relationship-select
  - tables/text-column
  - users-and-access/authorization
  - tutorial/orders
prerequisites:
  - tutorial/roles
---

Give the team a place to look up a customer by name and correct their contact details. You'll use those names in the orders list in the [next chapter](orders.md).

![The customer names that appear beside orders in Shop.](../../../art/orders-light.webp)

## Before you start

Complete [Decide who does what](roles.md). You'll use Olivia's and Sam's logins to check a different rule for customers.

## Customers have a model and contact storage

Generate the migration with `laravel make:migration create_customers_table`. Make email unique and allow a missing phone number. Index the name for sorting and the creation time for the dashboard.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000003_create_customers_table.rs#tutorial/customers/1]{meta='title="database/migrations/0001_01_01_000003_create_customers_table.rs"'}

Define `Customer`, `CustomerPolicy` and `CustomerFactory` together. Both roles can create and update contacts. The delete check returns a reason when the user isn't an admin.

::include[../../../rust/examples/shop/docs/tutorial/src/customers.rs#tutorial/customers/2]{meta='title="src/models/customer.rs"'}

Declare `mod customer;` in `src/models/mod.rs` and export all three types. Run `laravel migrate` and `cargo check`. You can create a customer without an order or a phone number.

## The team has a customer form and list

Give `CustomerResource` a `Form<Customer>` and a `Table<Customer>`. Use the name as the record title so the team can identify a customer in other parts of the panel.

::include[../../../rust/examples/shop/docs/tutorial/src/customers.rs#tutorial/customers/3]{meta='title="src/admin/resources/customers.rs"'}

The form checks email format and uniqueness. Its phone and country limits match the migration. In the list, the email sits below the searchable name so you can tell customers with the same name apart.

Declare the `customers` module in `src/admin/resources/mod.rs` and export `CustomerResource`. The resource refers to `Department::Sales`, which you'll define next.

## Customers appear under Sales

Keep your module declarations. Import `FormDefaults`, add **Sales** above **Catalog** and register `CustomerResource` in `panel()`. The form defaults also set up minute precision for order times.

::include[../../../rust/examples/shop/docs/tutorial/src/customers.rs#tutorial/customers/4]{meta='title="src/admin/mod.rs"'}

Sign in as Sam. Open **Sales** and choose **Customers**. Save a name, email and country. Try the same email on a second contact and check the validation message.

Search for part of the name, edit the phone number and sort by **Customer since**. Sam can save those changes. Only Olivia can delete the record. [Resource authorization](../../users-and-access/authorization.md) explains how the panel checks each operation.

## What you built

- Customer storage with a unique email and optional phone.
- A factory and a policy that reserves deletion for admins.
- A contact editor and searchable list under **Sales**.

## Next

[Connect customers, products and orders](orders.md)
