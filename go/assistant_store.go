package halogen

import "context"

// ConversationStore keeps the users' conversations with the panel's
// assistant, in tables of the application's database that halogen:install
// --assistant writes.
type ConversationStore interface {
	// HasTable reports whether the database has the store's tables.
	HasTable(ctx context.Context) (bool, error)
}
