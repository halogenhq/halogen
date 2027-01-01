// Package policies says what each role of the magazine's staff may do in the
// admin panel, as the Rust Forge's policies do: by the staff
// member's Role, never by who they are.
package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewPanel lets every staff member into the admin panel.
var ViewPanel = ability.New("AdminPolicy", "view_panel", allow)

// ViewAnalytics lets the admins and editors open the website's analytics
// from the sidebar.
var ViewAnalytics = ability.New("AdminPolicy", "view_analytics", editors("Only editors read the analytics"))

// RequiresMultiFactorAuthentication asks the admins and the editors, who
// publish, change the settings and keep the staff, for a second factor: the
// panel sends one without it to set one up before anything else.
func RequiresMultiFactorAuthentication() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanEdit())
	}
}

// ViewActivity lets the editor-in-chief and the board, the admins and the
// viewers, review the newsroom's changes on the Activity page.
var ViewActivity = ability.New("AdminPolicy", "view_activity", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleViewer)
})

// ExportActivity lets the editor-in-chief alone take the log out of the
// newsroom as a file.
var ExportActivity = ability.New("AdminPolicy", "export_activity", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
})

// ViewStyleGuide lets the staff who write and edit open the style guide
// from the user menu.
var ViewStyleGuide = ability.New("AdminPolicy", "view_style_guide", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleEditor || user.Role.IsWriter() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The style guide is the writers'"))
})

// ViewSettings lets the editors, and the viewers and authors who read them,
// open the publication's settings.
var ViewSettings = ability.New("AdminPolicy", "view_settings", func(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() || user.Role == models.RoleViewer || user.Role == models.RoleAuthor {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The editors keep the publication's settings"))
})

// UpdateSettings lets only the editors save the publication's settings.
var UpdateSettings = ability.New("AdminPolicy", "update_settings", editors("Only editors change the settings"))

func allow(context.Context, *models.User) error {
	return nil
}

// The refusal is in English, and reads in the request's language.
func editors(refusal string) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() {
			return nil
		}

		return auth.Deny(lang.Get(ctx, refusal))
	}
}

// ShareScreens lets the editors and the admins share a screen that they
// saved with the newsroom, and pin it to everyone's sidebar.
var ShareScreens = ability.New("AdminPolicy", "share_screens", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role.CanEdit())
})
