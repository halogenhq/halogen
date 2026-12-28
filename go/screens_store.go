package halogen

import (
	"context"
	"encoding/json/jsontext"

	"halogenhq.dev/halogen/assistant"
)

// ScreenStore keeps the screens that the panel's assistant composed and the
// users saved, in a table of the application's database that halogen:install
// --assistant writes, such as assistant.NewScreens. A screen keeps its
// queries alone. Its place is the panel's path, followed by the tenant's key
// in a panel with tenants, and a user reaches their own screens and those
// that others shared in the place.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type ScreenStore interface {
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
	// List returns the screens in the place that the user saved, and those
	// that others shared there.
	List(ctx context.Context, user, place string) ([]assistant.SavedScreen, error)
	// Find returns the screen id in the place that the user saved, or that
	// another shared there, and false for any other.
	Find(ctx context.Context, user, place, id string) (assistant.SavedScreen, bool, error)
	// Save keeps screen as the user's in the place, titled title, unshared
	// and unpinned, and returns it.
	Save(ctx context.Context, user, place, title string, screen jsontext.Value) (assistant.SavedScreen, error)
	// Change sets what changes holds of the user's screen id in the place,
	// and reports whether they have it.
	Change(ctx context.Context, user, place, id string, changes assistant.ScreenChanges) (bool, error)
	// Delete removes the user's screen id in the place, and reports whether
	// they had it.
	Delete(ctx context.Context, user, place, id string) (bool, error)
}
