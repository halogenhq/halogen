package halogen

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/signature"
)

// UserForgetter is what a panel's store implements for ForgetUser, as each
// store of Halogen's own does.
type UserForgetter interface {
	// ForgetUser erases the user whose key as text is user from the store,
	// and returns how many rows it deleted or cleared.
	ForgetUser(ctx context.Context, user string) (int64, error)
}

// Forgotten is what ForgetUser did in one of the stores that the panels keep.
type Forgotten struct {
	// Store is what the store holds, such as "access tokens".
	Store string
	// Rows is how many rows it deleted or cleared.
	Rows int64
	// IsSkipped says that the store is the application's own and no
	// UserForgetter, so its rows are the application's to clear.
	IsSkipped bool
}

// ForgetUser erases the user whose key as text is id from every table that
// the panels of the users U keep, in one transaction, and returns what it did
// in each.
//
// It deletes the user's notifications, conversations, saved screens, saved
// views, dashboard layouts, muted threads, access tokens, connected apps and
// identities. It empties the messages that they wrote in the discussions,
// takes them out of the mentions of the others, and clears their ID from the
// activity log's entries.
//
// The user's own row stays, and so does what others wrote about them: their
// name in a message, in an entry's title and in its changes. Call it before
// you delete the user, while the tables still hold their ID:
//
//	if _, err := halogen.ForgetUser[models.User](ctx, user.AuthIdentifier()); err != nil {
//		return err
//	}
//	return model.Delete(ctx, user)
//
// A user who deletes their own account is forgotten without a call.
func ForgetUser[U auth.Authenticatable](ctx context.Context, id string) ([]Forgotten, error) {
	return forgetUser(ctx, reflect.TypeFor[U](), id)
}

// ForgetUser forgets a user of p's in every panel of its users' type.
func (p *panel) ForgetUser(ctx context.Context, id string) ([]Forgotten, error) {
	return forgetUser(ctx, p.users.Type(), id)
}

func forgetUser(ctx context.Context, kind reflect.Type, id string) ([]Forgotten, error) {
	// Users that are no model keep whatever text their keys are.
	if field, err := model.KeyField(kind); err == nil {
		if _, err := bind.ParseKey(id, field.Type); err != nil {
			return nil, fmt.Errorf("halogen: %q isn't the key of a %s: give the ID as the users' table holds it", id, kind)
		}
	}
	var forgotten []Forgotten
	err := db.Transaction(ctx, func(ctx context.Context) error {
		for _, registered := range registry.From(ctx).All() {
			p, ok := registered.(*panel)
			if !ok || p.users.Type() != kind {
				continue
			}
			for _, kept := range p.userStores() {
				done := Forgotten{Store: kept.name}
				if store, ok := kept.store.(UserForgetter); ok {
					rows, err := store.ForgetUser(ctx, id)
					if err != nil {
						return fmt.Errorf("halogen: the %s of the %s panel: %w", kept.name, p.id, err)
					}
					done.Rows = rows
				} else {
					done.IsSkipped = true
				}
				forgotten = withForgotten(forgotten, done)
			}
		}

		return nil
	})
	if err != nil {
		return nil, err
	}

	return forgotten, nil
}

// Panels may keep one table, whose second pass finds nothing left.
func withForgotten(forgotten []Forgotten, done Forgotten) []Forgotten {
	for i := range forgotten {
		if forgotten[i].Store == done.Store {
			forgotten[i].Rows += done.Rows
			forgotten[i].IsSkipped = forgotten[i].IsSkipped || done.IsSkipped

			return forgotten
		}
	}

	return append(forgotten, done)
}

type userStore struct {
	name  string
	store any
}

func (p *panel) userStores() []userStore {
	var stores []userStore
	add := func(name string, isKept bool, store any) {
		if isKept {
			stores = append(stores, userStore{name, store})
		}
	}
	add("discussion messages", p.discussions.given != nil, p.discussions.given)
	add("muted discussions", p.discussions.mutes != nil, p.discussions.mutes)
	// A store of another panel's users holds none of p's.
	add("notifications", p.notifications.store != nil && p.notifications.others == nil, p.notifications.store)
	add("conversations with the assistant", p.ai.conversations != nil, p.ai.conversations)
	add("saved screens", p.ai.screens != nil, p.ai.screens)
	add("saved views", p.savedViews != nil, p.savedViews)
	add("dashboard layouts", p.dashboardLayouts != nil, p.dashboardLayouts)
	add("access tokens", p.ai.tokens != nil, p.ai.tokens)
	add("connected apps", p.ai.oauth != nil, p.ai.oauth)
	if p.activity.log != nil {
		add("activity log entries", true, p.activity.log.given())
	}

	return stores
}

func (p *panel) forgetterProblems() []error {
	var problems []error
	for _, kept := range p.userStores() {
		if problem := signature.Mismatch[UserForgetter](kept.store, "ForgetUser(ctx context.Context, user string) (int64, error)"); problem != "" {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's store of %s has %s", p.id, kept.name, problem))
		}
	}

	return problems
}
