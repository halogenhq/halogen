// Package tests starts the application of the Go edition's page "Require
// verified email addresses" (docs/go/users-and-access/email-verification.md).
package tests

import (
	"os"
	"testing"

	"go.laravel.com/laraveltest"

	"shop/docs/users-and-access/email-verification/bootstrap"
)

func TestTheApplicationStarts(t *testing.T) {
	env := map[string]string{"APP_ENV": "testing"}
	if os.Getenv("DATABASE_URL") == "" {
		env["DATABASE_URL"] = "sqlite::memory:"
	}
	laraveltest.New(t, bootstrap.Options(), laraveltest.Env(env), laraveltest.RefreshDatabase, laraveltest.SeedOnce("database")).
		Get("/admin/login").AssertOK()
}
