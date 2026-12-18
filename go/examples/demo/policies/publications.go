package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// PublicationPolicy says who registers and keeps a publication in the portal.
type PublicationPolicy struct{}

// Publications is the publications' policy.
var Publications PublicationPolicy

// Create lets the admins launch a new title, from the page that
// registers one.
func (PublicationPolicy) Create() auth.Ability[models.User] {
	return publishes
}

// Update lets the admins edit the current title's profile.
func (PublicationPolicy) Update() auth.Ability[models.User] {
	return publishes
}

func publishes(ctx context.Context, user *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.publisher_admins"))
}
