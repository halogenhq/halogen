package samples

import (
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	palette "shop/docs/panels/command-palette/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestThePaletteOpensWithBothKeysAndWaits300Milliseconds(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.ForProducts(palette.Panel()).Renderer(react.New()).Resources(searchableProducts(), shop.Categories(), shop.Tags())
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	client.ActingAs(&staff).Get("/admin").AssertOK().
		AssertProp("panel.globalSearch.keyBindings", "mod+k /").
		AssertProp("panel.globalSearch.debounce", 300.0)
}

func searchableProducts() *Resource[models.Product] {
	return shop.Products().GloballySearchableAttributes(func(p *models.Product) []any { return []any{&p.Name} })
}

func TestThePanelRefusesAPaletteThatNothingOpens(t *testing.T) {
	for _, panel := range []*halogen.Panel[models.User]{
		shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).GlobalSearchKeyBindings(),
		shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).GlobalSearchDebounce(6 * time.Second),
	} {
		err := panel.Check()
		if err == nil {
			t.Fatal("the panel booted")
		}
		t.Log(err)
		if !strings.Contains(err.Error(), "GlobalSearch") {
			t.Errorf("the boot error doesn't name the setting: %v", err)
		}
	}
}
