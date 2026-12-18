package admin

import (
	"time"

	backup "github.com/halogenhq/halogen-backup/go"
	spatie "github.com/spatie/laravel-backup-go"

	"demo/models"
)

// The database and the public disk's covers and portraits, archived each
// night on the backups disk, of which backup:monitor expects an archive a
// day. The private disk holds what waits for a save and the subscribers'
// workbooks, which leave it within days. Its page is an item of the
// Administration desk of its own, as Health's is.
func nightlyBackups() *backup.Plugin[models.User] {
	return backup.New[models.User](func(cfg *spatie.Config) {
		cfg.Name = "the-forge"
		cfg.Files.Include = []string{"storage/app/public"}
		cfg.Disks = []string{"backups"}
		cfg.Monitors = []spatie.Monitor{{
			Name:   "the-forge",
			Disks:  []string{"backups"},
			Checks: []spatie.HealthCheck{spatie.MaximumAge(24 * time.Hour), spatie.MaximumStorage(5000 << 20)},
		}}
	}).NavigationGroup(deskAdministration)
}
