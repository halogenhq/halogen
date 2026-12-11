// Package migrations creates Shop's tables: its team and their sessions,
// and the catalog's categories, products and tags, under the names and in
// the order of Rust Shop's migrations of those tables.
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
	{Name: "0001_01_01_000004_create_categories_table", Run: createCategoriesTable},
	{Name: "0001_01_01_000005_create_products_table", Run: createProductsTable},
	{Name: "2026_12_10_006000_create_tags_table", Run: createTagsTable},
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
