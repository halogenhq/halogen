// Package migrations creates Shop's tables: its team and their sessions,
// its customers, and the catalog's categories, products and tags, under the
// names and in the order of Rust Shop's migrations of those tables.
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
	"go.laravel.com/session"
)

// All are Shop's migrations, in order.
var All = []db.Migration{
	{Name: "0001_01_01_000000_create_users_table", Run: createUsersTable},
	{Name: "0001_01_01_000001_create_sessions_table", Run: session.CreateTable},
	{Name: "0001_01_01_000003_create_customers_table", Run: createCustomersTable},
	{Name: "0001_01_01_000004_create_categories_table", Run: createCategoriesTable},
	{Name: "0001_01_01_000005_create_products_table", Run: createProductsTable},
	{Name: "2026_12_10_006000_create_tags_table", Run: createTagsTable},
	{Name: "2026_12_10_006001_create_product_tag_table", Run: createProductTagTable},
	{Name: "2026_12_10_006004_add_preferences_to_customers_table", Run: addPreferencesToCustomersTable},
	{Name: "2026_12_10_006006_add_stock_levels_to_products_table", Run: addStockLevelsToProductsTable},
	{Name: "2026_12_10_007000_add_listing_details_to_products_table", Run: addListingDetailsToProductsTable},
}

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

func createCustomersTable(ctx context.Context) error {
	return schema.Create(ctx, "customers", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("email").Unique()
		table.String("phone").Length(32).Nullable()
		table.String("country").Length(100)
		table.Timestamps()
		table.Index("name")
		table.Index("created_at")
	})
}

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
		table.Timestamps()
		table.Index("name")
	})
}

func createTagsTable(ctx context.Context) error {
	return schema.Create(ctx, "tags", func(table *schema.Blueprint) {
		table.ID()
		table.String("name").Unique()
		table.String("slug").Unique()
		table.Timestamps()
	})
}

func createProductTagTable(ctx context.Context) error {
	return schema.Create(ctx, "product_tag", func(table *schema.Blueprint) {
		table.ForeignID("product_id").Constrained().CascadeOnDelete()
		table.ForeignID("tag_id").Constrained().CascadeOnDelete()
		table.Unique("product_id", "tag_id")
		table.Index("tag_id")
	})
}

func addPreferencesToCustomersTable(ctx context.Context) error {
	return schema.Alter(ctx, "customers", func(table *schema.Blueprint) {
		table.Date("birthday").Nullable()
		table.JSON("newsletters").Nullable()
		table.Integer("discount").Default(0)
	})
}

func addStockLevelsToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.JSON("stock_levels").Nullable()
	})
}

// addListingDetailsToProductsTable adds what the store page shows of a
// product beyond its description: the words its search matches, its
// specifications, and the JSON-LD that search engines read.
func addListingDetailsToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.Text("keywords").Nullable()
		table.JSON("specifications").Nullable()
		table.Text("structured_data").Nullable()
	})
}
