package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// CreatePublication lets the admins launch a new title, from the page that
// registers one.
func CreatePublication() auth.Ability[models.User] {
	return publishes
}

// UpdatePublication lets the admins edit the current title's profile.
func UpdatePublication() auth.Ability[models.User] {
	return publishes
}

func publishes(_ context.Context, user *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny("The publisher's admins look after its titles.")
}
