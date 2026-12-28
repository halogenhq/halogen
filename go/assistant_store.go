package halogen

import (
	"context"
	"encoding/json/jsontext"
	"time"

	"halogenhq.dev/halogen/assistant"
)

// ConversationStore keeps the users' conversations with the panel's
// assistant, in tables of the application's database that halogen:install
// --assistant writes, such as assistant.NewConversations. A place is the
// panel's path after its domain when it has one, followed by the tenant's key
// in a panel with tenants, and every query of a user's conversations filters
// by the user and the place.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type ConversationStore interface {
	// HasTable reports whether the database has the store's tables.
	HasTable(ctx context.Context) (bool, error)
	// List returns at most limit of the user's conversations in the place,
	// the last one used first, after the conversation after unless it's
	// empty, and the ID to continue after when there are more.
	List(ctx context.Context, user, place, after string, limit int) ([]assistant.Conversation, string, error)
	// Find returns the user's conversation id in the place, and false when
	// they have none of that ID there.
	Find(ctx context.Context, user, place, id string) (assistant.Conversation, bool, error)
	// Messages returns the last limit messages of a conversation that Find
	// found, in their order.
	Messages(ctx context.Context, id string, limit int) ([]assistant.StoredMessage, error)
	// Rename sets the title of the user's conversation id in the place, and
	// reports whether they have it.
	Rename(ctx context.Context, user, place, id, title string) (bool, error)
	// Delete removes the user's conversation id in the place with its
	// messages, and reports whether they had it.
	Delete(ctx context.Context, user, place, id string) (bool, error)
	// Prune deletes the conversations of the panel at path, after its domain
	// when it has one, whose last message is older than before, with their
	// messages, and returns how many. With tenants, each tenant's place of the
	// panel goes too, and nested are the places of the panels at a path under
	// it, whose conversations stay.
	Prune(ctx context.Context, path string, tenants bool, nested []string, before time.Time) (int64, error)
	// Open starts the user's conversation in the place, titled title, with
	// the user's message of parts and the answer that runs.
	Open(ctx context.Context, user, place, title string, parts jsontext.Value) (assistant.Opened, error)
	// Continue adds the user's message of parts and the answer that runs to
	// the conversation id, and reports false when a run of it goes on. An
	// answer whose proposals wait completes, with what decline writes of it,
	// in the same transaction.
	Continue(ctx context.Context, id string, parts jsontext.Value, decline func(assistant.StoredMessage) (assistant.Written, error)) (assistant.Opened, bool, error)
	// Message returns the message id of a conversation that Find found.
	Message(ctx context.Context, conversation, id string) (assistant.StoredMessage, bool, error)
	// Write keeps what the answer id has written while it runs, and reports
	// false when it no longer runs.
	Write(ctx context.Context, id string, written assistant.Written) (bool, error)
	// ReplaceSteps keeps steps as the answer id's, on the condition that its
	// status is still status, as when a later run empties what it read.
	ReplaceSteps(ctx context.Context, id, status string, steps jsontext.Value) error
	// Touch marks the answer id as alive while its run waits, and reports
	// false when it no longer runs.
	Touch(ctx context.Context, id string) (bool, error)
	// End keeps the answer id's last writing with its status, and lets the
	// conversation run again. It reports false when the answer no longer ran.
	End(ctx context.Context, conversation, id, status string, written assistant.Written) (bool, error)
	// Stop ends the run of the conversation id, and reports whether one ran.
	Stop(ctx context.Context, id string) (bool, error)
	// Resume takes the answer id, which awaits the user's approval, back to
	// running, once, and reports false when another request took it first.
	Resume(ctx context.Context, conversation string, waiting assistant.StoredMessage) (bool, error)
	// Spend keeps the tokens that a step of the user's read and wrote, which
	// no deletion of a conversation takes back.
	Spend(ctx context.Context, user string, tokens int64) error
	// TokensSince returns the tokens of the user's steps since since.
	TokensSince(ctx context.Context, user string, since time.Time) (int64, error)
	// PruneSpent forgets the tokens spent before before.
	PruneSpent(ctx context.Context, before time.Time) error
}
