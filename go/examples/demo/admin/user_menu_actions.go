package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
	"demo/policies"
)

func userMenuActions() []*navigation.MenuItem {
	items := []*navigation.MenuItem{
		navigation.NewActionMenuItem(action.NewPanelAction(ClearMyDrafts{})),
	}
	if reset, ok := resetDemo(); ok {
		items = append(items, navigation.NewActionMenuItem(action.NewPanelAction(reset)))
	}

	return items
}

// ClearMyDrafts deletes the writer's own drafts of the current title at
// once, after they confirm, as when they start their pitches over. Their
// published posts stay.
type ClearMyDrafts struct{}

// Definition asks the writer to confirm, and says what stays.
func (ClearMyDrafts) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Clear my drafts").PastLabel("Cleared their drafts").
		Icon(schema.IconTrash).
		Color("danger").
		RequiresConfirmation().
		ModalDescription("Your unpublished posts are deleted. Your published posts stay.")
}

// Authorize offers the action to the writers alone, who keep drafts here.
func (ClearMyDrafts) Authorize(ctx context.Context, user *models.User) error {
	if !user.Role.IsWriter() {
		return auth.Deny(lang.Get(ctx, "Only writers keep drafts here."))
	}

	return nil
}

// Handle deletes the drafts. Each draft is locked as it's read, so that one
// an editor publishes or hands to another writer meanwhile is read as it is
// then, or waits for the delete. SQLite locks no rows, but its transaction
// fails, and runs again, when another write overtakes it.
func (ClearMyDrafts) Handle(ctx context.Context, user *models.User, _ struct{}) (*action.Result, error) {
	publication, _ := tenancy.Key[int64](ctx)
	count, err := db.TransactionValueWithAttempts(ctx, 3, func(ctx context.Context) (int, error) {
		drafts, err := model.Query[models.Post]().
			WhereEq("publication_id", publication).
			WhereEq("user_id", user.ID).
			WhereEq("published", false).
			LockForUpdate().
			Get(ctx)
		if err != nil {
			return 0, err
		}
		for _, draft := range drafts {
			if err := policies.DeletePost(&draft)(ctx, user); err != nil {
				return 0, err
			}
			if err := model.Delete(ctx, &draft); err != nil {
				return 0, err
			}
		}
		return len(drafts), nil
	})
	if err != nil {
		return nil, err
	}
	return action.Success(lang.Choice(ctx, count, "Deleted :count draft.", "Deleted :count drafts.")), nil
}
