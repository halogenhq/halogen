// Package migrations creates the tables of the page "Building a File
// Library" (docs/resources/file-library.md).
package migrations

//#region resources/file-library/migration
import (
	"context"

	"go.laravel.com/schema"
)

// CreateLibraryTables creates the library's tables, and the campaigns that
// use its pictures.
func CreateLibraryTables(ctx context.Context) error {
	if err := schema.Create(ctx, "folders", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.ForeignID("parent_id").Nullable().References("folders")
	}); err != nil {
		return err
	}
	if err := schema.Create(ctx, "assets", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
		table.String("file")
		table.ForeignID("folder_id").Nullable().Constrained()
	}); err != nil {
		return err
	}

	return schema.Create(ctx, "campaigns", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.ForeignID("picture_id").References("assets")
	})
}

//#endregion resources/file-library/migration
