# Getting Started

See what a Halogen panel looks like, choose where to start and run the example store.

## Introduction

Open-source admin panels for Laravel. Describe a form and a table for a model. Halogen gives you the pages, and your policies decide who can use them.

You write the panel in Go, inside your own application. You only write frontend code if you want a component of your own.

Most panels start with a **resource**, which gives one model its pages: a list, and a form to create and edit records. This one lists customers:

```go title="admin/customers.go" preview="A list of three customers with their email under the name and how many orders each has placed."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers lists the shop's customers with how many orders each placed,
// and writes their name, email and country.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
				table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
			)
		})
}

```

Your team can search and sort this list, and the form checks what they type. The columns come from your model, so a typo or a wrong type is found when you compile or start the application, before your team sees it.

## Where to start

- **You have an application already.** [Install Halogen](installation.md), then follow the [quickstart](quickstart.md) to add your first resource.
- **You want to learn by building.** The [tutorial](../tutorial/catalog.md) builds the admin of a small store called Shop, from an empty application to a deployed panel.
- **You know Filament.** [Coming from Filament](coming-from-filament.md) shows what is the same and what isn't.
- **You work with a coding agent.** [Install the skill](ai-coding-agents.md), so it reads the docs of the version you use.

To see what happens behind a page, read [How It Works](how-it-works.md).

## Try the example store

![The orders list of Shop, with customer names and shipping actions.](../../art/orders-light.webp)

Shop is the application that the tutorial builds, and most examples in these docs come from it. The finished store also has a few things that the tutorial leaves out, such as customer imports and stock alerts.

:::warning
The commands below use `migrate:fresh`, which drops every table first. Use a database that holds nothing you need.
:::

Start by cloning the repository:

```sh
git clone https://github.com/halogenhq/halogen
```

Shop runs on SQLite, so there is no database to set up. Create the tables with some sample data, then start the server:

```sh
cd halogen/go/examples/shop
export DATABASE_URL=sqlite:storage/database.sqlite
go run . migrate:fresh --seed
go run . serve --port=8080
```

Open `http://localhost:8080/admin` and log in as one of these users. The password is `password` for both:

- Olivia, an admin, with `admin@example.com`
- Sam, a member of the staff, with `staff@example.com`

Open a product as each of them. Olivia sees a **Cost** field and Sam doesn't, because the policy hides it from the staff.

For a larger example, look at The Forge, the admin of a software magazine. Its [README](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/README.md#serving-the-app) explains how to run it.

## If you're new to Laravel

Halogen builds on three parts of Laravel, so read about them first:

- [Migrations](https://laravel.com/go/docs/0.x/migrations) create your tables.
- [Models](https://laravel.com/go/docs/0.x/models) give you the fields to build forms and tables from.
- [Policies](https://laravel.com/go/docs/0.x/authorization) decide who may see and change a record.
