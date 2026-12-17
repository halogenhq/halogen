// Package migrations holds the migrations that the 0.5 upgrade guide asks for.
package migrations

//#region upgrade/0-5/consent-resource
import (
	"context"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// AddResourceToOAuthConsentsTable keeps each consent of 0.4 for the server that it was for, the
// panel's MCP server.
var AddResourceToOAuthConsentsTable = db.Migration{
	Name: "2026_12_17_140000_add_resource_to_halogen_oauth_consents_table",
	Run: func(ctx context.Context) error {
		mcp := config.From(ctx).App.URL + "/admin/mcp"
		return schema.Alter(ctx, "halogen_oauth_consents", func(table *schema.Blueprint) {
			table.String("resource").Default(mcp)
			table.Unique("user_id", "oauth_client_id", "resource")
			table.DropUnique("halogen_oauth_consents_user_id_oauth_client_id_unique")
		})
	},
}

//#endregion upgrade/0-5/consent-resource
