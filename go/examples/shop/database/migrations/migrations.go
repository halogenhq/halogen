// Package migrations creates Shop's tables: its team, their sessions and
// their notifications, the queue's jobs and batches, the customers, the
// catalog's categories, products and tags, the orders and their items, the
// store's settings, the workflows' runs and the imported rows, which its
// imports run on, and the tokens and the AI clients that act as the team,
// under the names and in the order of Rust Shop's migrations of those tables,
// and the queue's under the name that Laravel Go gives them. On
// PostgreSQL, it installs unaccent, which the panel's search folds accents
// with.
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/queue"
	"go.laravel.com/schema"
	"go.laravel.com/session"
	"go.laravel.com/workflow"
)

// All are Shop's migrations, in order.
var All = []db.Migration{
	{Name: "0001_01_01_000000_create_users_table", Run: createUsersTable},
	{Name: "0001_01_01_000001_create_sessions_table", Run: session.CreateTable},
	{Name: "0001_01_01_000002_create_unaccent_extension", Run: createUnaccentExtension},
	{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
	{Name: "0001_01_01_000003_create_customers_table", Run: createCustomersTable},
	{Name: "0001_01_01_000004_create_categories_table", Run: createCategoriesTable},
	{Name: "0001_01_01_000005_create_products_table", Run: createProductsTable},
	{Name: "0001_01_01_000006_create_orders_table", Run: createOrdersTable},
	{Name: "0001_01_01_000007_create_order_items_table", Run: createOrderItemsTable},
	{Name: "2026_12_10_001000_index_the_lists_and_relations", Run: indexTheListsAndRelations},
	{Name: "2026_12_10_004000_add_deleted_at_to_customers_table", Run: addDeletedAtToCustomersTable},
	{Name: "2026_12_10_004001_add_lock_version_to_orders_table", Run: addLockVersionToOrdersTable},
	{Name: "2026_12_10_005000_add_region_to_customers_table", Run: addRegionToCustomersTable},
	{Name: "2026_12_10_006000_create_tags_table", Run: createTagsTable},
	{Name: "2026_12_10_006001_create_product_tag_table", Run: createProductTagTable},
	{Name: "2026_12_10_006002_add_color_and_image_to_categories_table", Run: addColorAndImageToCategoriesTable},
	{Name: "2026_12_10_006003_add_sale_and_manual_to_products_table", Run: addSaleAndManualToProductsTable},
	{Name: "2026_12_10_006004_add_preferences_to_customers_table", Run: addPreferencesToCustomersTable},
	{Name: "2026_12_10_006005_add_delivery_to_orders_table", Run: addDeliveryToOrdersTable},
	{Name: "2026_12_10_006006_add_stock_levels_to_products_table", Run: addStockLevelsToProductsTable},
	{Name: "2026_12_10_007000_add_listing_details_to_products_table", Run: addListingDetailsToProductsTable},
	{Name: "2026_12_10_007001_add_tags_and_addresses_to_customers_table", Run: addTagsAndAddressesToCustomersTable},
	{Name: "2026_12_10_007002_add_page_to_categories_table", Run: addPageToCategoriesTable},
	{Name: "2026_12_10_008000_add_position_to_categories_table", Run: addPositionToCategoriesTable},
	{Name: "2026_12_10_009000_add_deleted_at_to_products_table", Run: addDeletedAtToProductsTable},
	{Name: "2026_12_10_009001_add_colors_to_products_table", Run: addColorsToProductsTable},
	{Name: "2026_12_10_009002_add_contact_channels_to_customers_table", Run: addContactChannelsToCustomersTable},
	{Name: "2026_12_10_010000_add_cost_to_products_table", Run: addCostToProductsTable},
	{Name: "2026_12_10_012000_create_notifications_table", Run: createNotificationsTable},
	{Name: "2026_12_10_013000_create_settings_table", Run: createSettingsTable},
	{Name: "2026_12_10_014000_add_locale_and_timezone_to_users_table", Run: addLocaleAndTimezoneToUsersTable},
	{Name: "2026_12_10_014001_create_stores_table", Run: createStoresTable},
	{Name: "2026_12_10_014002_create_store_user_table", Run: createStoreUserTable},
	secondFactors,
	{Name: "2026_12_10_015000_create_saved_views_table", Run: createSavedViewsTable},
	indexTheOrderLookups,
	workflowTables,
	{Name: "2026_12_10_019002_create_imported_rows_table", Run: createImportedRowsTable},
	{Name: "2026_12_10_020000_create_halogen_oauth_tables", Run: createOAuthTables},
	{Name: "2026_12_10_020001_create_halogen_access_tokens_table", Run: createAccessTokensTable},
	{Name: "2026_12_17_090000_add_summary_to_products_table", Run: addSummaryToProductsTable},
	stockAlertReorderPoints,
	{Name: "2026_12_17_150000_create_halogen_conversations_tables", Run: createConversationsTables},
	{Name: "2026_12_17_150001_create_halogen_screens_table", Run: createScreensTable},
	{Name: "2026_12_20_090000_add_curated_to_product_tag_table", Run: addCuratedToProductTagTable},
	{Name: "2026_12_20_151000_add_support_hours_to_settings_table", Run: addSupportHoursToSettingsTable},
	{Name: "2026_12_22_090000_add_key_fob_serial_to_users_table", Run: addKeyFobSerialToUsersTable},
	{Name: "2026_12_22_090000_add_icon_to_categories_table", Run: addIconToCategoriesTable},
}

//#region test-and-deploy/workers/3

// The imports run in workflows.
var workflowTables = db.Migration{Name: "2026_12_10_019001_create_workflow_tables", Run: workflow.CreateTables}

//#endregion test-and-deploy/workers/3

//#region reference/databases/1

//#region getting-started/tutorial/products-4

//#region tables/search/4

// PostgreSQL uses unaccent to fold accents in substring searches.
func createUnaccentExtension(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	_, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent")

	return err
}

//#endregion tables/search/4

//#endregion getting-started/tutorial/products-4

//#endregion reference/databases/1

//#region getting-started/tutorial/set-up-5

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

//#endregion getting-started/tutorial/set-up-5

//#region getting-started/tutorial-orders/customers-1

func createCustomersTable(ctx context.Context) error {
	return schema.Create(ctx, "customers", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("email").Unique()
		table.String("phone").Length(32).Nullable()
		table.String("country").Length(100)
		table.Timestamps()

		// The list's sort by name, and the dashboard's new customers.
		table.Index("name")
		table.Index("created_at")
	})
}

//#endregion getting-started/tutorial-orders/customers-1

//#region getting-started/tutorial/products-2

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

//#endregion getting-started/tutorial/products-2

//#region getting-started/tutorial/products-3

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

//#endregion getting-started/tutorial/products-3

//#region getting-started/tutorial-orders/1

//#region test-and-deploy/performance/large-tables-1

func createOrdersTable(ctx context.Context) error {
	return schema.Create(ctx, "orders", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("customer_id").Constrained()
		table.String("number").Length(20).Unique()
		table.String("status").Default("pending")
		table.Decimal("total", 10, 2)
		table.String("shipping_country").Length(100)
		table.Text("notes").Nullable()
		table.Timestamp("placed_at")
		table.Timestamp("shipped_at").Nullable()
		table.Timestamps()

		// The list, newest first on each status's tab, and the dashboard's days.
		table.Index("placed_at")
		table.Index("status", "placed_at")
	})
}

//#endregion test-and-deploy/performance/large-tables-1

//#endregion getting-started/tutorial-orders/1

//#region getting-started/tutorial-orders/2

func createOrderItemsTable(ctx context.Context) error {
	return schema.Create(ctx, "order_items", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("order_id").Constrained().CascadeOnDelete()
		table.ForeignID("product_id").Constrained()
		table.Integer("quantity")
		table.Decimal("unit_price", 10, 2)
		table.Timestamps()
	})
}

//#endregion getting-started/tutorial-orders/2

//#region getting-started/tutorial-ship/3

// What halogen:doctor asks of the panel: the key of each relation, and each column that a list sorts by.
func indexTheListsAndRelations(ctx context.Context) error {
	for _, indexed := range []struct {
		table   string
		columns []string
	}{
		{"orders", []string{"customer_id", "total"}},
		{"order_items", []string{"order_id", "product_id"}},
		{"products", []string{"category_id", "price", "stock", "status"}},
		{"customers", []string{"country"}},
		{"categories", []string{"name"}},
	} {
		err := schema.Alter(ctx, indexed.table, func(table *schema.Blueprint) {
			for _, column := range indexed.columns {
				table.Index(column)
			}
		})
		if err != nil {
			return err
		}
	}

	return nil
}

//#endregion getting-started/tutorial-ship/3

//#region resources/soft-deletes/1

func addDeletedAtToCustomersTable(ctx context.Context) error {
	return schema.Alter(ctx, "customers", func(table *schema.Blueprint) {
		// When a customer was deleted, which keeps them in the trash, with
		// their orders.
		table.Timestamp("deleted_at").Nullable()
	})
}

//#endregion resources/soft-deletes/1

//#region resources/lifecycle-hooks/stale-saves-1

func addLockVersionToOrdersTable(ctx context.Context) error {
	return schema.Alter(ctx, "orders", func(table *schema.Blueprint) {
		// Counts an order's saves, so that two of the team saving it within
		// the same second still conflict.
		table.BigInteger("lock_version").Default(0)
	})
}

//#endregion resources/lifecycle-hooks/stale-saves-1

func addRegionToCustomersTable(ctx context.Context) error {
	return schema.Alter(ctx, "customers", func(table *schema.Blueprint) {
		// The state, province or territory, for the countries whose addresses name one.
		table.String("region").Length(100).Nullable()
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

func addColorAndImageToCategoriesTable(ctx context.Context) error {
	return schema.Alter(ctx, "categories", func(table *schema.Blueprint) {
		table.String("color").Length(32).Nullable()
		table.String("image").Nullable()
	})
}

func addSaleAndManualToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.Decimal("sale_price", 10, 2).Nullable()
		table.Timestamp("sale_starts_at").Nullable()
		table.Timestamp("sale_ends_at").Nullable()
		table.String("manual").Nullable()
		table.String("manual_name").Nullable()
	})
}

func addPreferencesToCustomersTable(ctx context.Context) error {
	return schema.Alter(ctx, "customers", func(table *schema.Blueprint) {
		table.Date("birthday").Nullable()
		table.JSON("newsletters").Nullable()
		table.Integer("discount").Default(0)
	})
}

func addDeliveryToOrdersTable(ctx context.Context) error {
	return schema.Alter(ctx, "orders", func(table *schema.Blueprint) {
		table.String("shipping_method").Default("standard")
		table.Boolean("gift_wrap").Default(false)
		table.Time("deliver_after").Precision(0).Nullable()
		table.ForeignID("user_id").Nullable().References("users").NullOnDelete()
	})
}

func addStockLevelsToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.JSON("stock_levels").Nullable()
	})
}

// The words its search matches, its specifications, and the JSON-LD that search engines read.
func addListingDetailsToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.Text("keywords").Nullable()
		table.JSON("specifications").Nullable()
		table.Text("structured_data").Nullable()
	})
}

func addTagsAndAddressesToCustomersTable(ctx context.Context) error {
	return schema.Alter(ctx, "customers", func(table *schema.Blueprint) {
		table.JSON("tags").Nullable()
		table.JSON("addresses").Nullable()
	})
}

func addPageToCategoriesTable(ctx context.Context) error {
	return schema.Alter(ctx, "categories", func(table *schema.Blueprint) {
		table.JSON("page").Nullable()
	})
}

func addPositionToCategoriesTable(ctx context.Context) error {
	return schema.Alter(ctx, "categories", func(table *schema.Blueprint) {
		table.Integer("position").Default(0)
	})
}

func addIconToCategoriesTable(ctx context.Context) error {
	return schema.Alter(ctx, "categories", func(table *schema.Blueprint) {
		table.String("icon").Nullable()
	})
}

func addDeletedAtToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.Timestamp("deleted_at").Nullable()
	})
}

func addColorsToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.JSON("colors").Nullable()
	})
}

func addContactChannelsToCustomersTable(ctx context.Context) error {
	return schema.Alter(ctx, "customers", func(table *schema.Blueprint) {
		table.JSON("contact_channels").Nullable()
	})
}

func addCostToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.Decimal("cost", 10, 2).Nullable()
	})
}

// The line under a product's name on the store page, in each of the shop's languages.
func addSummaryToProductsTable(ctx context.Context) error {
	return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
		table.JSON("summary").Nullable()
	})
}

// When the support team answers, day by day, in the order of the week.
func addSupportHoursToSettingsTable(ctx context.Context) error {
	return schema.Alter(ctx, "settings", func(table *schema.Blueprint) {
		table.JSON("support_hours").Default("[]")
	})
}

// Whether the team chose a product's tag on its form, which the store lists first.
func addCuratedToProductTagTable(ctx context.Context) error {
	return schema.Alter(ctx, "product_tag", func(table *schema.Blueprint) {
		table.Boolean("curated").Default(false)
	})
}

//#region panels/notifications/database-2

func createNotificationsTable(ctx context.Context) error {
	return schema.Create(ctx, "notifications", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.JSON("data")
		table.Timestamp("read_at").Nullable()
		table.Timestamp("created_at")

		// The bell's pages, newest first, and its unread count.
		table.Index("user_id", "created_at", "id")
		table.Index("user_id", "read_at")
	})
}

//#endregion panels/notifications/database-2

func createSettingsTable(ctx context.Context) error {
	return schema.Create(ctx, "settings", func(table *schema.Blueprint) {
		table.ID()
		table.String("store_name")
		table.String("support_email")
		table.Decimal("free_shipping_threshold", 10, 2).Nullable()
		table.Timestamps()
	})
}

func addLocaleAndTimezoneToUsersTable(ctx context.Context) error {
	return schema.Alter(ctx, "users", func(table *schema.Blueprint) {
		table.String("locale").Length(35).Nullable()
		table.String("timezone").Length(64).Nullable()
	})
}

//#region tables/saved-views/2

func createSavedViewsTable(ctx context.Context) error {
	return schema.Create(ctx, "saved_views", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("panel")
		table.String("resource")
		table.String("name")
		table.JSON("state")
		table.Boolean("shared").Default(false)
		table.Boolean("is_default").Default(false)
		table.Timestamps()
		table.Index("user_id")
		table.Index("panel", "resource", "user_id")
	})
}

//#endregion tables/saved-views/2

//#region test-and-deploy/workers/4

// Each write records its row in its own transaction, so a chunk of the import that runs again skips them.
func createImportedRowsTable(ctx context.Context) error {
	return schema.Create(ctx, "imported_rows", func(table *schema.Blueprint) {
		table.String("import_id").Length(26)
		table.BigInteger("line")

		table.Primary("import_id", "line")
	})
}

//#endregion test-and-deploy/workers/4
