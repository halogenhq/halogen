package samples

import (
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/extending/asset-modules/admin"
	targets "shop/docs/extending/asset-modules/targets"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

var panels = halogen.For[models.User]()

type Resource[M any] = halogen.Resource[M, models.User]

func TestThePluginLoadsItsReactModuleOnAReactPanel(t *testing.T) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		RenderHooks(panels.NewRenderHook(schema.RenderHookSidebarNavEnd, "StockAlertsNotice").Props(struct{}{})).
		Plugins(targets.StockAlerts{})
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = panel
	}))
	user := client.Create(factories.User)
	modules := client.ActingAs(&user).Get("/admin").AssertOK().Prop[[]schema.AssetModule]("panel.assetModules")
	if len(modules) != 1 || !strings.Contains(modules[0].URL, "/vendor/stock-alerts/react/stock-alerts.js") ||
		!slices.Equal(modules[0].Components, []string{"StockAlertsNotice"}) {
		t.Errorf("the panel loads %v", modules)
	}
}

func TestTheBootRefusesAComponentThatNoModuleListsAndANameListedTwice(t *testing.T) {
	stepper := shop.Products().
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required(), form.NewCustomField(&p.Stock, "StockStepper"))
		}).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	for _, tc := range []struct {
		panel *halogen.Panel[models.User]
		want  string
	}{
		{halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(stepper, shop.Categories(), shop.Tags()), "which none of the panel's asset modules lists"},
		{admin.Panel().AssetModules(halogen.NewAssetModule(react.New(), "/build/more.js").Components("LoginHelp")), "both list LoginHelp"},
	} {
		err := tc.panel.Check()
		if err == nil || !strings.Contains(err.Error(), tc.want) {
			t.Errorf("the boot error %v doesn't say %q", err, tc.want)
		}
		t.Log(err)
	}
	halogentest.AssertPanelBoots(t, admin.Panel())
}
