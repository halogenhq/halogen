package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// VenuePolicy says who keeps the meetups' venues.
type VenuePolicy struct{}

// Venues is the venues' policy.
var Venues VenuePolicy

// ViewAny lets every staff member read the venues, where the meetups
// they write up and attend are held.
func (VenuePolicy) ViewAny() auth.Ability[models.User] {
	return allow
}

// View lets every staff member read a venue's page.
func (VenuePolicy) View(*models.Venue) auth.Ability[models.User] {
	return allow
}

// Create lets the community team book a venue.
func (VenuePolicy) Create() auth.Ability[models.User] {
	return books
}

// Update lets the community team fix a venue's details.
func (VenuePolicy) Update(*models.Venue) auth.Ability[models.User] {
	return books
}

// Delete lets the community team drop a venue.
func (VenuePolicy) Delete(*models.Venue) auth.Ability[models.User] {
	return books
}

// ViewDetails lets the admins and the moderators, who open the venue on
// the night, read its details: its door code, its Wi-Fi and who to call.
func (VenuePolicy) ViewDetails() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleModerator)
	}
}

func books(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.community_books_venues"))
}
