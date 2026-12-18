package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// PortalPolicy says who writes in the contributors' portal.
type PortalPolicy struct{}

// Portal is the portal's policy.
var Portal PortalPolicy

// ViewPortal lets the magazine's writers, staff and freelance, into the
// contributors' portal at /write: the editors, the community team and the
// board work in /admin.
func (PortalPolicy) ViewPortal() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.IsWriter() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.portal_for_writers"))
	}
}
