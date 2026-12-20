package migrations

//#region upgrade/0-5/token-panel
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// AddPanelToAccessTokensTable gives each token of 0.4 to the panel that
// issued it, Shop's one panel at /admin.
var AddPanelToAccessTokensTable = db.Migration{
	Name: "2026_12_20_100000_add_panel_to_halogen_access_tokens_table",
	Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "halogen_access_tokens", func(table *schema.Blueprint) {
			table.String("panel").Default("/admin")
		})
	},
}

//#endregion upgrade/0-5/token-panel
