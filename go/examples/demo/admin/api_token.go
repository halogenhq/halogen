package admin

import (
	"context"

	"go.laravel.com/str"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Admins rotate a departing writer's token and hand a new colleague theirs.
// Anyone else gets neither the section nor its field, and the server ignores
// a token that they send.
func apiAccess(u *models.User) form.Component {
	return form.NewSection(newsroom.Words.Label("staff.api_access")).
		Description(newsroom.Words.Label("staff.api_access_help")).
		Icon(schema.IconLock).
		VisibleFor(policies.ManageAPITokens).
		Schema(
			form.NewTextInput(&u.APIToken).
				Label(newsroom.Words.Label("staff.api_token")).
				MinLength(32).
				MaxLength(255).
				HelperText(newsroom.Words.Label("staff.api_token_help")).
				SuffixAction(action.NewFormAction(RegenerateAPIToken{})).
				SuffixAction(action.NewCopyClientAction(newsroom.Words.Label("staff.copy_token"), &u.APIToken).Icon(schema.IconCopy)),
		)
}

// RegenerateAPIToken replaces the API token in a staff member's form, such as
// a departing writer's, after the admin confirms. The form shows the new
// token at once, to copy, and the save writes it.
type RegenerateAPIToken struct{}

// Definition asks the admin to confirm, since the current token stops
// working.
func (RegenerateAPIToken) Definition(d *action.Definition[models.User, struct{}]) *action.Definition[models.User, struct{}] {
	return d.Label(newsroom.Words.Label("staff.regenerate_token")).
		Icon(schema.IconRefreshCw).
		IconButton().
		RequiresConfirmation().
		ModalHeading(newsroom.Words.Label("staff.regenerate_token_heading")).
		ModalDescription(newsroom.Words.Label("staff.regenerate_token_description"))
}

// Authorize lets the admins alone replace a token.
func (RegenerateAPIToken) Authorize(ctx context.Context, user *models.User, _ *models.User) error {
	return policies.ManageAPITokens()(ctx, user)
}

// Handle puts a new token in the form.
func (RegenerateAPIToken) Handle(_ context.Context, state *form.State, u *models.User, _ *models.User) (*action.Result, error) {
	state.Set(&u.APIToken, new(str.Random(40)))

	return action.None(), nil
}
