package admin

import (
	"halogenhq.dev/halogen"

	profile "shop/docs/users-and-access/profile/page"
	"shop/models"
)

// ProfilePage returns the profile of docs/users/profile.md.
func ProfilePage() *halogen.Page[profile.Profile, models.User] {
	return profile.ProfilePage()
}
