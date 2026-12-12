package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ViewAnyVenues lets every staff member read the venues, where the meetups
// they write up and attend are held.
func ViewAnyVenues() auth.Ability[models.User] {
	return allow
}

// ViewVenue lets every staff member read a venue's page.
func ViewVenue(*models.Venue) auth.Ability[models.User] {
	return allow
}

// CreateVenue lets the community team book a venue.
func CreateVenue() auth.Ability[models.User] {
	return books
}

// UpdateVenue lets the community team fix a venue's details.
func UpdateVenue(*models.Venue) auth.Ability[models.User] {
	return books
}

// DeleteVenue lets the community team drop a venue.
func DeleteVenue(*models.Venue) auth.Ability[models.User] {
	return books
}

// ViewVenueDetails lets the admins and the moderators, who open the venue on
// the night, read its details: its door code, its Wi-Fi and who to call.
func ViewVenueDetails() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleModerator)
	}
}

// books allows the community team, and denies the rest.
func books(_ context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny("The community team books venues.")
}
