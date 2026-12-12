package doctor

import (
	"context"

	"halogenhq.dev/halogen/savedviews"
)

// SavedViews returns what the doctor finds of the table that keeps views:
// that the database lacks it or can't read it, or nothing.
func SavedViews(ctx context.Context, views *savedviews.Views) []string {
	exists, err := views.HasTable(ctx)
	switch {
	case err != nil:
		return []string{"The table of saved views can't be read: " + err.Error()}
	case !exists:
		return []string{"The database has no table of saved views, which the lists' Views menus read: run its migration."}
	default:
		return nil
	}
}
