package admin

import (
	"context"

	"go.laravel.com/str"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// Admins rotate a departing writer's token and hand a new colleague theirs.
// Anyone else gets neither the section nor its field, and the server ignores
// a token that they send.
func apiAccess(u *models.User) form.Component {
	return form.NewSection("API access").
		Description("The magazine's API reads the token").
		Icon(schema.IconLock).
		VisibleFor(policies.ManageAPITokens).
		Schema(
			form.NewTextInput(&u.APIToken).
				Label("API token").
				Password().
				Revealable().
				MinLength(32).
				MaxLength(255).
				HelperText("Copy a regenerated token before you save: the form shows it once").
				SuffixAction(action.NewFormAction(RegenerateAPIToken{})).
				SuffixAction(action.NewCopyClientAction("Copy", &u.APIToken).Icon(schema.IconCopy)),
		)
}

// RegenerateAPIToken replaces the API token in a staff member's form, such as
// a departing writer's, after the admin confirms. The form shows the new
// token at once, to copy, and the save writes it.
type RegenerateAPIToken struct{}

// Definition asks the admin to confirm, since the current token stops
// working.
func (RegenerateAPIToken) Definition(d *action.Definition[models.User, struct{}]) *action.Definition[models.User, struct{}] {
	return d.Label("Regenerate").PastLabel("Regenerated the API token").
		Icon(schema.IconRefreshCw).
		IconButton().
		RequiresConfirmation().
		ModalHeading("Regenerate the API token").
		ModalDescription("Apps that use the current token stop working once you save")
}

// Authorize lets the admins alone replace a token.
func (RegenerateAPIToken) Authorize(ctx context.Context, user *models.User, _ *models.User) error {
	return policies.ManageAPITokens()(ctx, user)
}

// Handle puts a new token in the form.
func (RegenerateAPIToken) Handle(_ context.Context, state *form.State, u *models.User, _ *models.User, _ struct{}) (*action.Result, error) {
	state.Set(&u.APIToken, new(str.Random(40)))

	return action.None(), nil
}
