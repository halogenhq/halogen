---
title: Build the Shop
description: Build a store panel in Go where admins maintain the catalog and the team looks after customers and ships orders.
type: tutorial
related:
  - tutorial/set-up
  - getting-started/compatibility
  - getting-started/new-to-laravel
  - concepts/request-lifecycle
---

Olivia runs the store. Sam packs the orders. Give them a panel where they can find a customer, check the items in an order and mark it shipped. Both can look up a price, but only Olivia can change it.

![Shop's orders list with customer names, status tabs and shipping actions.](../../../art/orders-light.webp)

## Before you start

Check [Requirements and compatibility](../getting-started/compatibility.md). Have Go, the Laravel CLI, Node.js for the starter frontend and a disposable database ready. The examples use PostgreSQL. Read [Laravel foundations](../getting-started/new-to-laravel.md) if this is your first Laravel for Go application.

## The team has a panel

[Set up the shop](set-up.md) starts with a fresh application. Give each user a role, register the panel and sign in with both development accounts.

Work in the same application throughout. Each sample names its destination. Keep the file's package declaration and use your module path in place of `shop` in application imports.

## The catalog and sales workflow have records

1. [Manage products and categories](products.md) puts Headphones under Audio and lets the team find products by name.
2. [Decide who does what](roles.md) gives admins control of catalog writes. Try a forbidden URL as Sam.
3. [Manage customers](customers.md) gives both roles a contact list.
4. [Connect customers, products and orders](orders.md) adds sales history. Find a customer by name on an order and count their orders on the customer list.

## The team can ship and inspect orders

[Ship orders with an action](actions.md) checks each order before it leaves the warehouse. [Show an order](view-page.md) puts the packing list under the order. [Build the shop's dashboard](dashboard.md) lets you follow an order as it moves between statuses.

## The application has verification and deployment steps

[Test the shop](tests.md) checks the five resources and both roles. [Deploy the shop](ship.md) uses the database report to choose indexes and prepares the application binary.

The screenshots show [Shop](https://github.com/halogenhq/halogen/tree/main/go/examples/shop), which also has features such as imports and saved views. The tutorial's tests run against the resources you build in these chapters.

## What you built

- A plan for the team's catalog and order work.
- A way to check each role's permissions.
- A path through testing and deployment.

## Next

[Set up the shop](set-up.md)
