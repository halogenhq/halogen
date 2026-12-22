package migrations

//#region integrations/screens/model
import (
	"context"

	"go.laravel.com/schema"
)

func createScreensTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_screens", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.String("panel")
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.Text("title")
		table.LongText("screen")
		table.Boolean("shared").Default(false)
		table.Boolean("pinned").Default(false)
		table.Timestamps()

		table.Index("panel", "user_id")
		table.Index("panel", "shared")
	})
}

//#endregion integrations/screens/model
