// Package policies says what each role of the magazine's staff may do in the
// admin panel, as The Forge's Rust edition's policies do: by the staff
// member's Role, never by who they are.
package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// AdminPolicy says what each role may do in the admin panel beyond its resources.
type AdminPolicy struct{}

// Admin is the panel's own policy.
var Admin AdminPolicy

// ViewPanel lets every staff member into the admin panel.
func (AdminPolicy) ViewPanel() auth.Ability[models.User] {
	return allow
}

// ViewAnalytics lets the admins and editors open the website's analytics
// from the sidebar.
func (AdminPolicy) ViewAnalytics() auth.Ability[models.User] {
	return editors("refusals.editors_read_analytics")
}

// RequiresMultiFactorAuthentication asks the admins and the editors, who
// publish, change the settings and keep the staff, for a second factor: the
// panel sends one without it to set one up before anything else.
func (AdminPolicy) RequiresMultiFactorAuthentication() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanEdit())
	}
}

// ViewActivity lets the editor-in-chief and the board, the admins and the
// viewers, review the newsroom's changes on the Activity page.
func (AdminPolicy) ViewActivity() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleViewer)
	}
}

// ViewStyleGuide lets the staff who write and edit open the style guide
// from the user menu.
func (AdminPolicy) ViewStyleGuide() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role == models.RoleEditor || user.Role.IsWriter() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.style_guide_writers"))
	}
}

// ViewSettings lets the editors, and the viewers and authors who read them,
// open the publication's settings.
func (AdminPolicy) ViewSettings() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() || user.Role == models.RoleViewer || user.Role == models.RoleAuthor {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.editors_keep_settings"))
	}
}

// UpdateSettings lets only the editors save the publication's settings.
func (AdminPolicy) UpdateSettings() auth.Ability[models.User] {
	return editors("refusals.editors_change_settings")
}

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
func (AdminPolicy) ShareScreens() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanEdit())
	}
}
