// Package configuration starts the panels of the Go edition's page "Panel
// configuration".
package configuration

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"

	"shop/database/factories"
	minimal "shop/docs/panels/configuration/admin"
	files "shop/docs/panels/configuration/files"
	writes "shop/docs/panels/configuration/writes"
	"shop/models"
	"shop/tests"
)

func TestThePanelsStart(t *testing.T) {
	for _, panel := range []*halogen.Panel[models.User]{minimal.Panel(), writes.Panel(), files.Panel()} {
		client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
			o.Packages[len(o.Packages)-1] = panel
		}))
		admin := client.Create(factories.User)
		client.ActingAs(&admin).Get("/admin").AssertOK()
	}
}
