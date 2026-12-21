// Package tests starts Shop for its tests, on its seed, in a database of
// each test's own: PostgreSQL when DATABASE_URL names one, and SQLite in
// memory otherwise.
package tests

//#region test-and-deploy/set-up-tests/3
import (
	"os"
	"testing"

	"go.laravel.com/laraveltest"

	"shop/bootstrap"
)

// New returns a client of Shop, seeded.
func New(t testing.TB, with ...laraveltest.Option) *laraveltest.Client {
	env := map[string]string{"APP_ENV": "testing"}
	if os.Getenv("DATABASE_URL") == "" {
		env["DATABASE_URL"] = "sqlite::memory:"
	}
	with = append([]laraveltest.Option{
		laraveltest.Env(env),
		laraveltest.RefreshDatabase,
		laraveltest.SeedOnce("database"),
	}, with...)

	return laraveltest.New(t, bootstrap.Options(), with...)
}

//#endregion test-and-deploy/set-up-tests/3
