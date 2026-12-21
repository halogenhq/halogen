package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	build "shop/docs/extending/build-a-plugin/admin"
	"shop/docs/extending/build-a-plugin/plugins"
	index "shop/docs/extending/plugins/admin"
	install "shop/docs/extending/plugins/install/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestThePanelsPlaceTheNotice(t *testing.T) {
	for name, sample := range map[string]struct {
		panel func() *halogen.Panel[models.User]
		place schema.RenderHook
	}{
		"index":   {index.Panel, schema.RenderHookSidebarNavEnd},
		"install": {install.Panel, schema.RenderHookSidebarNavStart},
		"build":   {build.Panel, schema.RenderHookSidebarNavStart},
	} {
		t.Run(name, func(t *testing.T) {
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
				options.Packages = []laravel.Package{sample.panel()}
			}))
			admin := client.Create(factories.User)
			hooks := client.ActingAs(&admin).Get("/admin").AssertOK().Prop[[]map[string]any]("panel.renderHooks")
			if len(hooks) != 1 || hooks[0]["hook"] != string(sample.place) {
				t.Errorf("the notice renders at %v", hooks)
			}
		})
	}
}

func TestTheGeneratedPluginBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(plugins.StockAlerts{}))
}
