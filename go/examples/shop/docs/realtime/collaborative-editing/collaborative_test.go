// Package collaborative runs the panels of the Go edition's page "Write rich
// text together" apart from the other samples, since the drafts table it
// migrates needs a test database of its own.
package collaborative

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/realtime/collaborative-editing/admin"
	"shop/docs/realtime/collaborative-editing/migrations"
	retention "shop/docs/realtime/collaborative-editing/retention"
	"shop/policies"
	"shop/tests"
)

func TestTheDescriptionIsShared(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages[len(o.Packages)-1] = shop.ForProducts(admin.Panel()).Resources(admin.Products(), shop.Categories(), shop.Tags())
	}))
	user := client.Create(factories.User)
	page := client.ActingAs(&user).Get("/admin/products/aria-wireless-headphones/edit").AssertOK()
	if !strings.Contains(page.Body, `"collaborative":true`) {
		t.Error("the description isn't collaborative")
	}
	halogentest.AssertPanelBoots(t, shop.ForProducts(retention.Panel()).Resources(admin.Products(), shop.Categories(), shop.Tags()))
}

func TestTheBootRefusesACollaborativeFieldWithoutDrafts(t *testing.T) {
	err := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Resources(admin.Products(), shop.Categories(), shop.Tags()).Check()
	if err == nil || !strings.Contains(err.Error(), "CollaborationDrafts") {
		t.Fatalf("the boot error is %v", err)
	}
	t.Log(err)
}
