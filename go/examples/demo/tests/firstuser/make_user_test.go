// Package firstuser makes the first administrator on an empty database, which a
// package that seeds its own cannot hold.
package firstuser

import (
	"cmp"
	"context"
	"os"
	"path/filepath"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/halogentest"

	"demo/bootstrap"
	"demo/database/migrations"
	"demo/models"
)

// make:halogen-user takes the staff member's role, which the panel's access
// reads, and keeps no user whom every panel turns away.

func TestTheFirstAdministratorIsMadeWithTheRoleThatOpensThePanel(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{
		Drivers:    bootstrap.Options().Drivers,
		Migrations: migrations.All[:4],
		Packages: []laravel.Package{
			console.New[models.User](),
			halogen.NewPanel("office", func() auth.Ability[models.User] {
				return func(_ context.Context, user *models.User) error { return auth.Allow(user.Role == models.RoleAdmin) }
			}).Renderer(halogentest.NewFixtureRenderer()),
		},
	}, laraveltest.Env(map[string]string{"APP_URL": "https://ann:secret@example.com/shop", "DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}), laraveltest.RefreshDatabase)
	made := func(email string) bool {
		t.Helper()
		exists, err := model.Query[models.User]().WhereEq("email", email).Exists(client.Context())
		if err != nil {
			t.Fatal(err)
		}
		return exists
	}

	client.Command("make:halogen-user --name='Linh Tran' --email=linh@theforge.example --password='a long secret' --role=viewer").
		AssertExitCode(1).
		AssertErrorOutputContains("no panel lets this user in")
	if made("linh@theforge.example") {
		t.Error("a user whom no panel lets in was kept")
	}
	client.Command("make:halogen-user --name='Linh Tran' --email=linh@theforge.example --password='a long secret' --role=admin --verified").
		AssertSuccessful().
		AssertErrorOutputContains("User linh@theforge.example created. Log in at https://example.com/shop/office")
	linh, err := model.Query[models.User]().WhereEq("email", "linh@theforge.example").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if linh.Role != models.RoleAdmin || linh.EmailVerifiedAt == nil {
		t.Errorf("the administrator is %+v", linh)
	}
	client.Command("make:halogen-user --name=Minh --email=minh@theforge.example --password='a long secret' --role=viewer --force").
		AssertSuccessful().
		AssertErrorOutputMissing("Log in at")
	if !made("minh@theforge.example") {
		t.Error("--force made no user")
	}

	for _, refused := range []struct{ email, password, says string }{
		{"an@theforge.example", "short", "password field must be at least"},
		{"An <an@theforge.example>", "a long secret", "must be a valid email address"},
		{"linh@theforge.example", "a long secret", "has already been taken"},
	} {
		client.Command("make:halogen-user --name=An --email='" + refused.email + "' --password='" + refused.password + "' --role=admin").
			AssertExitCode(1).
			AssertErrorOutputContains(refused.says)
	}
	if made("an@theforge.example") || made("An <an@theforge.example>") {
		t.Error("a user whom the rules refuse was made")
	}
}

type member struct {
	ID              int64
	Email, Password string
}

func (member) TableName() string         { return "members" }
func (m member) AuthIdentifier() string  { return strconv.FormatInt(m.ID, 10) }
func (m member) AuthPassword() string    { return m.Password }
func (member) AuthRememberToken() string { return "" }

func TestTheInstallerLooksForTheTableOfTheUsers(t *testing.T) {
	for table, migrates := range map[string]bool{"members": false, "users": true} {
		base := t.TempDir()
		if err := os.WriteFile(filepath.Join(base, "go.mod"), []byte("module app\n"), 0o644); err != nil {
			t.Fatal(err)
		}
		client := laraveltest.New(t, laravel.Options{
			Drivers: bootstrap.Options().Drivers,
			Migrations: []db.Migration{{Name: "0001_create_table", Run: func(ctx context.Context) error {
				return schema.Create(ctx, table, func(blueprint *schema.Blueprint) { blueprint.ID() })
			}}},
			Packages: []laravel.Package{console.New[member]()},
		}, laraveltest.Env(map[string]string{"APP_BASE_PATH": base, "DATABASE_URL": "sqlite::memory:"}), laraveltest.RefreshDatabase)

		ran := client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful()
		if migrates {
			ran.AssertErrorOutputContains("laravel migrate")
		} else {
			ran.AssertErrorOutputMissing("laravel migrate")
		}
	}
}

func TestTheFirstAdministratorWaitsForTheMigrations(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{
		Drivers:  bootstrap.Options().Drivers,
		Packages: []laravel.Package{console.New[models.User]()},
	}, laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite::memory:"}))

	client.Command("make:halogen-user").
		AssertExitCode(1).
		AssertErrorOutputContains("The database has no users table. Run laravel migrate first.").
		AssertErrorOutputMissing("What is the user's name?")
}
