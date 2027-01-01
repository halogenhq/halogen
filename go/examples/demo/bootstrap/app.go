// Package bootstrap configures The Forge: its database, its seed, its admin
// panel and its contributors' portal.
package bootstrap

import (
	"context"

	webhookclient "github.com/spatie/laravel-webhook-client-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/schedule"

	"halogenhq.dev/halogen/console"

	"demo/admin"
	"demo/database/migrations"
	"demo/database/seeders"
	"demo/features"
	"demo/handlers/login"
	"demo/lang"
	"demo/models"
	"demo/resources"
	"demo/routes"
	"demo/services"
	"demo/write"
)

// Options returns The Forge's application: PostgreSQL, MySQL, MariaDB or
// SQLite, as DATABASE_URL says, Halogen's commands, the admin panel at /admin
// with the roles of its staff's personas, the contributors' portal at /write,
// the magazine's login page, the page that verification links open, and the
// disk that the backups go to.
func Options() laravel.Options {
	panel := admin.Panel()

	return laravel.Options{
		Routes: laravel.Routes{Web: routes.Web, Health: "/up"},
		Middleware: func(m *laravel.Middleware, _ *config.Config) {
			m.Web.Append(auth.Session[models.User]{})
		},
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.Filesystems.Disks["backups"] = config.LocalDisk{Root: "storage/app/backups"}
		},
		Drivers:      []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations:   migrations.All,
		Morphs:       []any{models.Post{}, models.Meetup{}},
		Seeders:      seeders.All,
		Views:        resources.Views,
		Services:     laravel.BuildServices(services.New),
		Packages:     []laravel.Package{console.New[models.User](), admin.MediaLibrary(), panel, admin.NewPersonas(panel), write.Panel(), newsletterCalls()},
		Translations: lang.Files,
		Features:     features.All,
		Schedule:     tasks,
		Listeners:    append(admin.Listeners(), laravel.Listen(login.WatchForGuesses)),
		Jobs:         []any{admin.ReindexPost{}, admin.SendIssueEmail{}, login.WarnOfGuesses{}},
	}
}

// The newsletter's provider calls /webhooks/newsletter outside the website's
// middleware, since it has no session and no token against forgery.
func newsletterCalls() *webhookclient.Package {
	return webhookclient.New(func(cfg *webhookclient.Config) {
		cfg.Endpoints = []webhookclient.Endpoint{admin.Newsletter.Endpoint("/webhooks/newsletter")}
	})
}

// The panels sweep their stale files on a schedule of their own. The
// Operations plugin's Schedule page follows each task by its name.
func tasks(_ context.Context, s *schedule.Schedule) {
	// What the admins' Health page shows, and who hears of a check that fails.
	s.Command("health:check").EveryMinute()
	// The night's backup, after the old archives go, never beside one that an
	// admin started, and the morning's check of the destination.
	s.Command("backup:clean --isolated").DailyAt("01:00")
	s.Command("backup:run --isolated").DailyAt("01:30")
	s.Command("backup:monitor").DailyAt("09:00")
	// The monitor keeps a month of the tasks' runs.
	s.Command("schedule-monitor:prune").DailyAt("02:00")
	// The calls of the newsletter's provider, which name its readers, go after
	// a month.
	s.Command("webhook-client:prune").Daily()
}
