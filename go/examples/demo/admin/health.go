package admin

import (
	health "github.com/halogenhq/halogen-health/go"
	checks "github.com/spatie/laravel-health-go"

	"demo/models"
)

// What an issue needs to go out: the database, the cache that holds the
// writers' sessions, and room on the disk for the covers and the subscribers'
// workbooks. Its page is an item of the Administration desk of its own, rather
// than one of the Website cluster's, so that the sidebar counts what fails.
func websiteHealth() *health.Plugin[models.User] {
	return health.New[models.User](func(config *checks.Config) {
		config.Checks = []checks.Registration{
			checks.Register("Database", checks.DatabaseCheck{}),
			checks.Register("Cache", checks.CacheCheck{}),
			// Its card shows the share of the disk in use, as 41%, under the
			// plugin's name for the check.
			checks.Register("UsedDiskSpace", checks.UsedDiskSpaceCheck{WarnAbove: 70, FailAbove: 90}),
		}
	}).NavigationGroup(deskAdministration)
}
