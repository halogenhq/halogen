package halogen

import (
	"context"
	"encoding/json/jsontext"
	"time"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/internal/users"
)

// discussionStore is a DiscussionStore whose users the engine holds.
type discussionStore interface {
	Post(ctx context.Context, message discussions.NewMessage) (string, error)
	Edit(ctx context.Context, id, body string, mentions []jsontext.Value) error
	Delete(ctx context.Context, id string) error
	Latest(ctx context.Context, context discussions.ContextRef) (string, error)
	Keys(ctx context.Context, panel, contextType string) ([]string, error)
	Forget(ctx context.Context, panel, contextType string, keys []string) (int64, error)
	HasTable(ctx context.Context) (bool, error)

	page(ctx context.Context, context discussions.ContextRef, before string, limit int) ([]storedMessage, error)
	find(ctx context.Context, context discussions.ContextRef, id string) (*storedMessage, error)
	unread(ctx context.Context, context discussions.ContextRef, reader auth.Authenticatable, seen string) (int64, error)
	participants(ctx context.Context, context discussions.ContextRef, thread string) ([]auth.Authenticatable, error)
	users(ctx context.Context, keys []string) ([]auth.Authenticatable, error)
	searchUsers(ctx context.Context, search string, limit int) ([]auth.Authenticatable, error)
}

type storedMessage struct {
	id, parent string
	author     auth.Authenticatable
	body       string
	mentions   []jsontext.Value
	createdAt  time.Time
	editedAt   *time.Time
	deletedAt  *time.Time
}

type discussionsOf[U auth.Authenticatable] struct{ DiscussionStore[U] }

func (s discussionsOf[U]) page(ctx context.Context, context discussions.ContextRef, before string, limit int) ([]storedMessage, error) {
	page, err := s.Page(ctx, context, before, limit)
	if err != nil {
		return nil, err
	}
	stored := make([]storedMessage, len(page))
	for i := range page {
		stored[i] = heldMessage(&page[i])
	}

	return stored, nil
}

func (s discussionsOf[U]) find(ctx context.Context, context discussions.ContextRef, id string) (*storedMessage, error) {
	found, err := s.Find(ctx, context, id)
	if err != nil || found == nil {
		return nil, err
	}
	stored := heldMessage(found)

	return &stored, nil
}

func (s discussionsOf[U]) unread(ctx context.Context, context discussions.ContextRef, reader auth.Authenticatable, seen string) (int64, error) {
	return s.Unread(ctx, context, users.As[U](reader), seen)
}

func (s discussionsOf[U]) participants(ctx context.Context, context discussions.ContextRef, thread string) ([]auth.Authenticatable, error) {
	found, err := s.Participants(ctx, context, thread)

	return users.HeldAll(found), err
}

func (s discussionsOf[U]) users(ctx context.Context, keys []string) ([]auth.Authenticatable, error) {
	found, err := s.Users(ctx, keys)

	return users.HeldAll(found), err
}

func (s discussionsOf[U]) searchUsers(ctx context.Context, search string, limit int) ([]auth.Authenticatable, error) {
	found, err := s.SearchUsers(ctx, search, limit)

	return users.HeldAll(found), err
}

func heldMessage[U auth.Authenticatable](message *discussions.StoredMessage[U]) storedMessage {
	return storedMessage{
		id: message.ID, parent: message.Parent, author: users.Held(message.Author), body: message.Body, mentions: message.Mentions,
		createdAt: message.CreatedAt, editedAt: message.EditedAt, deletedAt: message.DeletedAt,
	}
}
