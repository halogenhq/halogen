# Building the Catalog

Set up a store's admin panel and give it products, categories and two roles.

## Introduction

In this tutorial you build the admin panel of Shop, a small online store. Two people use it. Olivia runs the store and sets the prices. Sam packs the orders and looks things up.

![The product editor of Shop, with price, stock, photos and category.](../../art/product-light.webp)

### What you will build

The tutorial has four chapters, and each one ends with something you can use:

1. **The catalog**, on this page: products, categories and what each role may do.
2. [**Customers and orders**](customers-and-orders.md): a list the team works through, and a page for each order.
3. [**Actions and the dashboard**](actions-and-dashboard.md): a button that ships orders, and charts of the sales.
4. [**Testing and shipping**](testing-and-shipping.md): tests, health checks and a deployment.

If you only want to add one resource to a panel you already have, follow the [quickstart](../getting-started/quickstart.md) instead.

You may compare your code with the finished store at any time. [Try the example store](../getting-started/index.md#example-apps) explains how to run it.

## Setting up the shop

You need the [tools that Halogen requires](../getting-started/installation.md#requirements), the Laravel CLI, Node for the starter's frontend and an empty PostgreSQL database named `shop`.

Create the application and add Halogen:

```sh
laravel new shop --go
cd shop
go get halogenhq.dev/halogen/console
```

Check that `bootstrap/app.go` lists `postgres.Driver` in `Drivers`. Then set the name and the connection in `.env`, and keep the application key that is already there:

```ini
APP_NAME=Shop
DATABASE_URL=postgres://localhost/shop
```

The samples import packages from a module called `shop`. If yours has another name, change the imports to match.

### Adding a role to the user

Olivia and Sam may do different things, so each user needs a role. Declare the roles above `User`, and add a `Role` field of type `Role` with the tag `json:"role"` to it:

```go title="models/user.go"

// Role is what a member of the shop's team does, which the policies read.
type Role string

// The roles of the team.
const (
	// RoleAdmin keeps the catalog.
	RoleAdmin Role = "admin"
	// RoleStaff reads it.
	RoleStaff Role = "staff"
)

```

Replace the user factory too, and keep its `Unverified` state:

```go title="database/factories/user.go"
import (
	"go.laravel.com/factory"

	"shop/models"
)

// User makes an admin whose password is "password", unless a state says
// otherwise.
var User = factory.New(func(fake *factory.Faker) models.User {
	return models.User{
		Name:            fake.Name(),
		Email:           fake.Unique().Email(),
		EmailVerifiedAt: new(fake.Now()),
		Password:        fake.Password(),
		Role:            models.RoleAdmin,
	}
})

// Staff makes the user one of the staff.
func Staff(_ *factory.Faker, user *models.User) {
	user.Role = models.RoleStaff
}

```

The table needs the column as well. Replace the migration that creates the users, and keep the others as they are:

```go title="database/migrations/0001_01_01_000000_create_users_table.go"

func createUsersTable(ctx context.Context) error {
	return schema.Create(ctx, "users", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("email").Unique()
		table.Timestamp("email_verified_at").Nullable()
		table.String("password")
		table.String("role")
		table.RememberToken()
		table.Timestamps()
	})
}

```

### Creating the panel

In `bootstrap/app.go`, import `halogenhq.dev/halogen/console` and add Halogen's commands to `Packages`, as `console.New[models.User]()`. Then run the installer:

```sh tab="React" tab-group="renderer"
laravel halogen:install --renderer react
go mod tidy
```

```sh tab="Svelte" tab-group="renderer"
laravel halogen:install --renderer svelte
go mod tidy
```

```sh tab="Vue" tab-group="renderer"
laravel halogen:install --renderer vue
go mod tidy
```

It writes your panel in the `admin` package and lists it after the commands. `Packages` then holds these two, beside what the starter has there:

```go title="bootstrap/app.go"
options.Packages = append(options.Packages, console.New[models.User](), admin.Panel())
```

Next, decide who may open the panel. Everyone in Shop's users table works for the store, so the rule lets every user in:

```go title="policies/policies.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the whole team into the admin panel.
func ViewPanel() auth.Ability[models.User] {
	return everyone
}

func everyone(context.Context, *models.User) error {
	return nil
}

```

:::warning
Shop keeps its customers in a table of their own. If your users table also holds customers, don't use this rule, because it would let them into the panel.
:::

### Creating the team

A seeder adds Olivia and Sam:

```go title="database/seeders/team.go"
import (
	"context"
	"time"

	"go.laravel.com/hash"
	"go.laravel.com/model"

	"shop/models"
)

// Both log in with the password "password".
var members = []struct {
	name  string
	email string
	role  models.Role
}{
	{"Olivia Martin", "admin@example.com", models.RoleAdmin},
	{"Sam Rivera", "staff@example.com", models.RoleStaff},
}

func team(ctx context.Context) error {
	password, err := hash.Make(ctx, "password")
	if err != nil {
		return err
	}
	for _, member := range members {
		user := models.User{
			Name:            member.name,
			Email:           member.email,
			EmailVerifiedAt: new(time.Now()),
			Password:        password,
			Role:            member.role,
		}
		if err := model.Create(ctx, &user); err != nil {
			return err
		}
	}

	return nil
}

```

Call it from the `database` seeder, in place of what the starter has there, and end the function with `return nil`:

```go title="database/seeders/seeders.go"
if err := team(ctx); err != nil {
	return err
}
```

Next, create the tables and fill them. You will do this a few times in this tutorial.

:::warning
`migrate:fresh` drops every table first. Make sure that `DATABASE_URL`, in `.env` and in your shell, points to a database that holds nothing you need.
:::

```sh
laravel migrate:fresh --seed
```

Both accounts have the password `password`, so never seed them in production.

### Adding the store's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from [Shop's public files](https://github.com/halogenhq/halogen/tree/main/examples/shop/public) into `public/`.

Next, give the panel a home page of its own. Write a dashboard with an empty slug, which puts it at `/admin` itself. It has no widgets until the third chapter:

```go title="admin/dashboard.go"
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// ShopDashboard opens at the root of the panel.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("")
}

```

Then replace the generated panel with this one:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// panels declares what this package's panel shows its users.
var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)

// Panel returns the team's panel at /admin.
func Panel() *halogen.Panel[models.User] {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		BrandName("Shop").
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("1.75rem").
		Favicon("/favicon.svg").
		Dashboards(ShopDashboard())

	return panel
}

```

Start the application:

```sh
laravel dev
```

Open `/admin` and sign in as Olivia, with `admin@example.com` and `password`. You see Shop's logo and an empty dashboard.

## Products and categories

Each product belongs to a category, and a category may sit under another one.

### Creating the tables

Create three migrations. The timestamp in each filename keeps them in order, so the categories exist before the products that refer to them. Each command also lists its migration in `migrations.go`. Keep the imports it writes, and add `go.laravel.com/db` to the first one:

```sh
laravel make:migration create_unaccent_extension
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

The first one lets a [search](../tables/searching.md) for "cafe" find "Café" on PostgreSQL. Your database user needs permission to install the extension:

```go title="database/migrations/create_unaccent_extension.go"
import (
	"context"

	"go.laravel.com/db"
)

// PostgreSQL uses unaccent to fold accents in substring searches.
func createUnaccentExtension(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	_, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent")

	return err
}

```

A category has a parent, which may be empty:

```go title="database/migrations/create_categories_table.go"

func createCategoriesTable(ctx context.Context) error {
	return schema.Create(ctx, "categories", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("parent_id").Nullable().References("categories").NullOnDelete()
		table.String("name")
		table.String("slug").Unique()
		table.Timestamps()
		table.Index("parent_id")
	})
}

```

A product has a price, a stock count and a status:

```go title="database/migrations/create_products_table.go"

func createProductsTable(ctx context.Context) error {
	return schema.Create(ctx, "products", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("category_id").Constrained()
		table.String("name")
		table.String("slug").Unique()
		table.String("sku").Length(32).Unique()
		table.Text("description").Nullable()
		table.Decimal("price", 10, 2)
		table.Integer("stock").Default(0)
		table.String("status").Default("draft")
		table.Boolean("featured").Default(false)
		table.JSON("images").Nullable()
		table.Timestamps()
		table.Index("name")
	})
}

```

### Writing the models

The product's status is an enum with a label, a color and an icon for each case. The form uses all three, and the list uses the label and the color:

```go title="models/catalog.go"
import (
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
)

// ProductStatus is whether a product is on sale.
type ProductStatus string

// The statuses of a product.
const (
	// ProductStatusDraft is a product still being written up, which the store doesn't show.
	ProductStatusDraft ProductStatus = "draft"
	// ProductStatusActive is a product on sale.
	ProductStatusActive ProductStatus = "active"
	// ProductStatusArchived is a retired product kept for order history.
	ProductStatusArchived ProductStatus = "archived"
)

// ProductStatuses are the statuses of a product, in the order the panel lists them.
var ProductStatuses = []ProductStatus{ProductStatusDraft, ProductStatusActive, ProductStatusArchived}

// Label returns the status as the panel shows it.
func (s ProductStatus) Label() string {
	switch s {
	case ProductStatusActive:
		return "Active"
	case ProductStatusArchived:
		return "Archived"
	default:
		return "Draft"
	}
}

// Color supplies the status colour for badges and buttons.
func (s ProductStatus) Color() schema.Color {
	switch s {
	case ProductStatusActive:
		return schema.ColorSuccess
	case ProductStatusArchived:
		return schema.ColorWarning
	default:
		return schema.ColorGray
	}
}

// Icon supplies the status icon.
func (s ProductStatus) Icon() schema.Icon {
	switch s {
	case ProductStatusActive:
		return schema.IconCircleCheck
	case ProductStatusArchived:
		return schema.IconArchive
	default:
		return schema.IconPencil
	}
}

// Product belongs to a category and uses its slug in URLs.
type Product struct {
	model.Model

	ID          int64           `json:"id"`
	CategoryID  int64           `json:"category_id"`
	Name        string          `json:"name"`
	Slug        string          `json:"slug"`
	SKU         string          `json:"sku" db:"sku"`
	Description *string         `json:"description"`
	Price       numeric.Decimal `json:"price"`
	Stock       int             `json:"stock" db:",default"`
	Status      ProductStatus   `json:"status" db:",default"`
	Featured    bool            `json:"featured" db:",default"`
	CreatedAt   time.Time       `json:"created_at"`
	UpdatedAt   time.Time       `json:"updated_at"`
	// Images are the paths of the product's photos on the public disk, the first the cover on the store's pages.
	Images   *db.JSON[[]string] `json:"images"`
	Category *Category          `json:"category,omitzero" model:"belongs_to"`
}

// RouteKeyName names a product in its URLs by its slug.
func (Product) RouteKeyName() string {
	return "slug"
}

```

The product uses its slug in addresses, as in `/admin/products/aria-headphones/edit`. The category goes in the same file:

```go title="models/catalog.go"

// Category is a shelf of the catalog, under another one or at its top.
type Category struct {
	model.Model

	ID        int64     `json:"id"`
	ParentID  *int64    `json:"parent_id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Parent        *Category `json:"parent,omitzero" model:"belongs_to,foreign_key=parent_id"`
	Products      []Product `json:"products,omitzero" model:"has_many"`
	ProductsCount *int64    `json:"products_count,omitzero" model:"count"`
}

```

Add factories for both, which the tests will use:

```go title="database/factories/product.go"
import (
	"strings"

	"go.laravel.com/factory"

	"shop/models"
)

// Category makes a shelf at the top of the catalog.
var Category = factory.New(func(fake *factory.Faker) models.Category {
	return models.Category{
		Name: fake.Words(2),
		Slug: fake.Unique().Slug(),
	}
})

// Product makes a draft product, none in stock, on a shelf of its own.
var Product = factory.New(func(fake *factory.Faker) models.Product {
	return models.Product{
		Name:  fake.Words(3),
		Slug:  fake.Unique().Slug(),
		SKU:   "SKU-" + strings.ToUpper(fake.Unique().Alphanumeric(6)),
		Price: fake.Decimal(5, 500, 2),
	}
}).For(Category)

```

Each model also needs abilities that say what a user may do. They allow everything until the end of this chapter, where you change them. These are the product's:

```go title="policies/policies.go"

// ViewAnyProducts lets the whole team list the products.
func ViewAnyProducts() auth.Ability[models.User] {
	return everyone
}

// CreateProduct lets the team add a product.
func CreateProduct() auth.Ability[models.User] {
	return everyone
}

// UpdateProduct lets the team change a product.
func UpdateProduct(*models.Product) auth.Ability[models.User] {
	return everyone
}

// DeleteProduct lets the team delete a product.
func DeleteProduct(*models.Product) auth.Ability[models.User] {
	return everyone
}

```

And these are the category's:

```go title="policies/policies.go"

// ViewAnyCategories lets the whole team list the categories.
func ViewAnyCategories() auth.Ability[models.User] {
	return everyone
}

// CreateCategory lets the team add a category.
func CreateCategory() auth.Ability[models.User] {
	return everyone
}

// UpdateCategory lets the team change a category.
func UpdateCategory(*models.Category) auth.Ability[models.User] {
	return everyone
}

// DeleteCategory lets the team delete a category.
func DeleteCategory(*models.Category) auth.Ability[models.User] {
	return everyone
}

```

### Filling the catalog

Copy [catalog.go](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/catalog.go) to `database/seeders/`. It holds eight categories and eighteen products. Call it after the team:

```go title="database/seeders/seeders.go"
if err := catalog(ctx); err != nil {
	return err
}

```

Then create everything again. This deletes what you added by hand:

```sh
laravel migrate:fresh --seed
```

### Creating the product resource

Most of this file is the form. A wide column holds the details, the price and the photos, and a narrow one holds the status and the category. On a small screen, the narrow column goes below the wide one:

```go title="admin/products.go" preview="A product form with sections for the details, the price, the photos, the status and the category."
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

const slugPattern = `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`

// Products lists the catalog and edits a product on its own page.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		NavigationIcon(schema.IconPackage).
		NavigationGroup("Catalog").
		NavigationSort(1).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
				form.NewGroup().Schema(
					form.NewSection("Details").Columns(2).Schema(
						form.NewTextInput(&p.Name).Required().MaxLength(255),
						form.NewTextInput(&p.Slug).
							DeriveFrom(&p.Name, schema.DeriveTransformSlug).
							Required().
							MaxLength(255).
							Regex(slugPattern).
							Unique(),
						form.NewRichEditor(&p.Description).
							ToolbarButtons(
								[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
								[]schema.RichEditorTool{schema.RichEditorToolH2, schema.RichEditorToolH3, schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
								[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
							).
							ColumnSpanFull(),
					),
					form.NewSection("Pricing & inventory").Columns(3).Schema(
						form.NewTextInput(&p.Price).
							Prefix("$").
							Required().
							MinValue(0).
							Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 2}}),
						form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
						form.NewTextInput(&p.Stock).
							MinValue(0).
							Default(0).
							Suffix("units").
							HelperText("Reordered below 10 units."),
					),
					form.NewSection("Media").Schema(
						form.NewFileUpload(&p.Images).
							HiddenLabel().
							Image().
							Disk("public").
							Directory("products").
							Reorderable().
							MaxFiles(8),
					),
				),
				form.NewGroup().WithoutGrow().Schema(
					form.NewSection("Status").Schema(
						form.NewToggleButtons(&p.Status).
							EnumOptions(models.ProductStatuses...).
							EnumColors(models.ProductStatuses...).
							EnumIcons(models.ProductStatuses...).
							Default(models.ProductStatusDraft).
							Grouped().
							HiddenLabel(),
						form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
					),
					form.NewSection("Organization").Schema(
						form.NewTreeSelect(&p.CategoryID, &p.Category, &p.Category.Name, &p.Category.ParentID).Label("Category").Required(),
					),
				),
			))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
				table.NewTextColumn(&p.Category.Name).Label("Category"),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
				table.NewTextColumn(&p.Status).
					Badge().
					EnumLabels(models.ProductStatuses...).
					EnumColors(models.ProductStatuses...).
					Sortable(),
			).Filters(
				table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
				table.NewRelationshipSelectFilter(&p.Category, &p.Category.Name).Label("Category"),
			)
		})
}

```

These parts of the file may be unfamiliar:

- The status tells its own label, color and icon. `EnumOptions`, `EnumColors` and `EnumIcons` read them. The [enums page](../resources/enums.md) says what else reads them.
- `DeriveFrom` writes the slug while Olivia types the name, until she changes the slug herself.
- The [file upload](../forms/file-upload.md) takes up to eight photos, which she may drag into order. They are stored on the `public` disk.
- The [tree select](../forms/relationship-select.md#tree-selects) shows the categories under their parents.
- A product starts as a draft, until Olivia changes its status.
- The two [filters](../tables/filters.md) narrow the list to a status or a category.

### Creating the category resource

A category has three fields, so it doesn't need pages of its own. Use `Simple` to open the create and edit forms in a [modal](../resources/listing-records.md#simple-resources) over the list:

```go title="admin/categories.go" preview="A category list with parents and product counts, and the open row menu for Headphones."
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories edits the catalog tree in modals.
func Categories() *Resource[models.Category] {
	return panels.NewResource[models.Category]().
		Simple().
		Policy(Policy[models.Category]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		NavigationIcon(schema.IconFolderTree).
		NavigationGroup("Catalog").
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).
					DeriveFrom(&c.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Unique(),
				form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).
					Label("Parent").
					IgnoreRecord(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewTextColumn(&c.Parent.Name).
					Label("Parent").
					Placeholder("Top level"),
				table.NewCountTextColumn(&c.Products).Label("Products").Sortable(),
			)
		})
}

```

A category can't be its own parent. The `IgnoreRecord` method leaves it out of the list of parents, along with everything under it.

### Adding both to the panel

Register both resources in `Panel`, before it returns, under a group in the sidebar. Import `halogenhq.dev/halogen/navigation` and `halogenhq.dev/halogen/schema` for the group and its icon:

```go title="admin/panel.go"
panel.NavigationGroups(navigation.NewGroup("Catalog").Icon(schema.IconStore)).
	Resources(Products(), Categories())
```

Try it out:

1. Open **Products** and search for "Aria".
2. Edit the product, change its price and save.
3. Filter the list by status, and sort it by price.
4. Open **Categories**, edit **Audio** and look at **Parent**. Audio isn't offered, and neither is Headphones, which sits under it.

## Giving each role its permissions

So far, Sam can change a price. Only Olivia should do that, so the staff may read the catalog but not change it.

Start with the category's abilities:

```go title="policies/policies.go"

func keepsCatalog(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin changes the catalog.")
}

// ViewAnyCategories lets the whole team list the categories.
func ViewAnyCategories() auth.Ability[models.User] {
	return everyone
}

// CreateCategory lets an admin add a category.
func CreateCategory() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateCategory lets an admin change a category.
func UpdateCategory(*models.Category) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteCategory lets an admin delete a category.
func DeleteCategory(*models.Category) auth.Ability[models.User] {
	return keepsCatalog
}

```

The product's abilities use the same `keepsCatalog` rule:

```go title="policies/policies.go"

// ViewAnyProducts lets the whole team list the products.
func ViewAnyProducts() auth.Ability[models.User] {
	return everyone
}

// CreateProduct lets an admin add a product.
func CreateProduct() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateProduct lets an admin change a product.
func UpdateProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteProduct lets an admin delete a product.
func DeleteProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

```

Sign in as Sam, with `staff@example.com` and `password`. He can search and read both lists, and the buttons to create, edit and delete are gone.

Then let him open `/admin/products/create` directly. The answer is `403`, because the [policy](../users/policies.md) checks every request and not only the buttons.

## Next steps

The store has something to sell. Next, give it [customers and orders](customers-and-orders.md).
