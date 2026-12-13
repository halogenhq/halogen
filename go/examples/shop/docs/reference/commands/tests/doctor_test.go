// Package tests holds the doctor's test of the Go edition's page "Console
// commands" (docs/go/reference/commands.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"shop/docs/deployment/doctor/migrations"
	"shop/tests"
)

//#region reference/commands/17

func TestTheShopPassesTheDoctor(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
	}))
	client.Command("halogen:doctor --strict").AssertSuccessful()
}

//#endregion reference/commands/17
