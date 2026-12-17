package halogen

import "context"

// ScreenStore keeps the screens that the panel's assistant composed and the
// users saved, in a table of the application's database that halogen:install
// --assistant writes.
type ScreenStore interface {
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
}
