// Package policies says what each role of the magazine's staff may do in the
// admin panel, as The Forge's Rust edition's policies do: by the staff
// member's Role, never by who they are.
package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewPanel lets every staff member into the admin panel.
var ViewPanel = ability.New("AdminPolicy", "view_panel", allow)

// ViewAnalytics lets the admins and editors open the website's analytics
// from the sidebar.
var ViewAnalytics = ability.New("AdminPolicy", "view_analytics", editors("refusals.editors_read_analytics"))

// RequiresMultiFactorAuthentication asks the admins and the editors, who
// publish, change the settings and keep the staff, for a second factor: the
// panel sends one without it to set one up before anything else.
var RequiresMultiFactorAuthentication = ability.New("AdminPolicy", "requires_multi_factor_authentication", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role.CanEdit())
})

// ViewActivity lets the editor-in-chief and the board, the admins and the
// viewers, review the newsroom's changes on the Activity page.
var ViewActivity = ability.New("AdminPolicy", "view_activity", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleViewer)
})

// ViewStyleGuide lets the staff who write and edit open the style guide
// from the user menu.
var ViewStyleGuide = ability.New("AdminPolicy", "view_style_guide", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleEditor || user.Role.IsWriter() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.style_guide_writers"))
})

// ViewSettings lets the editors, and the viewers and authors who read them,
// open the publication's settings.
var ViewSettings = ability.New("AdminPolicy", "view_settings", func(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() || user.Role == models.RoleViewer || user.Role == models.RoleAuthor {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.editors_keep_settings"))
})

// UpdateSettings lets only the editors save the publication's settings.
var UpdateSettings = ability.New("AdminPolicy", "update_settings", editors("refusals.editors_change_settings"))

func allow(context.Context, *models.User) error {
	return nil
}

// The refusal is a key of the Records catalog, read in the request's
// language.
func editors(refusal string) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, refusal))
	}
}

// ShareScreens lets the editors and the admins share a screen that they
// saved with the newsroom, and pin it to everyone's sidebar.
var ShareScreens = ability.New("AdminPolicy", "share_screens", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role.CanEdit())
})
