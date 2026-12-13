// Package tests starts The Forge for its tests, on its seed, in a database
// of each test's own: PostgreSQL when DATABASE_URL names one, and SQLite in
// memory otherwise.
package tests

import (
	"os"
	"path/filepath"
	"runtime"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"demo/bootstrap"
	"demo/database/seeders"
)

// key is The Forge's application key in its tests, which encrypts the seed's
// secrets the same in every run, so that a seeded copy of the database that
// an earlier run left decrypts in this one, as The Forge's Rust edition's
// tests do with the same key.
const key = "base64:dGhlLWZvcmdlLWNvbmZvcm1hbmNlLWNhc2VzLWtleSE="

// root is The Forge's directory, whose public directory holds its asset
// module and theme, wherever a test runs.
var root = func() string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Dir(filepath.Dir(file))
}()

// New returns a client of The Forge, seeded.
func New(t testing.TB, with ...laraveltest.Option) *laraveltest.Client {
	return NewOf(t, bootstrap.Options(), with...)
}

// NewOf returns a client of The Forge whose options are options, seeded, as
// a fixture that changes a panel of bootstrap.Options' builds it.
func NewOf(t testing.TB, options laravel.Options, with ...laraveltest.Option) *laraveltest.Client {
	env := map[string]string{
		"APP_BASE_PATH": root,
		"APP_NAME":      "The Forge",
		"APP_ENV":       "testing",
		"APP_URL":       "http://localhost",
		"APP_KEY":       key,
	}
	if os.Getenv("DATABASE_URL") == "" {
		env["DATABASE_URL"] = "sqlite::memory:"
	}
	with = append([]laraveltest.Option{
		laraveltest.Env(env),
		laraveltest.RefreshDatabase,
		laraveltest.SeedOnce("database"),
		laraveltest.FakeDisk("local", "public"),
	}, with...)

	client := laraveltest.New(t, options, with...)
	// SeedOnce builds server databases before FakeDisk installs each test's library.
	if err := seeders.ArticleImages(client.Context()); err != nil {
		t.Fatal(err)
	}
	return client
}
