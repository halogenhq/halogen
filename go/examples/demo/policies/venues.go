package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyVenues lets every staff member read the venues, where the meetups
// they write up and attend are held.
var ViewAnyVenues = ability.New("VenuePolicy", "view_any", allow)

// ViewVenue lets every staff member read a venue's page.
var ViewVenue = ability.NewRecord("VenuePolicy", "view", func(ctx context.Context, user *models.User, _ *models.Venue) error {
	return allow(ctx, user)
})

// CreateVenue lets the community team book a venue.
var CreateVenue = ability.New("VenuePolicy", "create", books)

// UpdateVenue lets the community team fix a venue's details.
var UpdateVenue = ability.NewRecord("VenuePolicy", "update", func(ctx context.Context, user *models.User, _ *models.Venue) error {
	return books(ctx, user)
})

// DeleteVenue lets the community team drop a venue.
var DeleteVenue = ability.NewRecord("VenuePolicy", "delete", func(ctx context.Context, user *models.User, _ *models.Venue) error {
	return books(ctx, user)
})

// ViewVenueDetails lets the admins and the moderators, who open the venue on
// the night, read its details: its door code, its Wi-Fi and who to call.
var ViewVenueDetails = ability.New("VenuePolicy", "view_details", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleModerator)
})

func books(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The community team books venues."))
}
