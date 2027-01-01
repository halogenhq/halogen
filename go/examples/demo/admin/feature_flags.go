package admin

import (
	featureflags "github.com/halogenhq/halogen-feature-flags/go"

	"demo/models"
)

// The flags in the Operations cluster, each turned on or off for a colleague
// by their email.
func rollouts() *featureflags.Plugin[models.User] {
	return featureflags.New[models.User]().
		FeatureScope(func(u *models.User) *string { return &u.Email }).
		Cluster(Operations)
}
