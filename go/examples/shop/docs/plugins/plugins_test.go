// Package plugins boots the panels of the plugin pages' examples.
package plugins

import (
	"testing"

	"go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	build "shop/docs/plugins/build/admin"
	"shop/docs/plugins/build/plugins"
	index "shop/docs/plugins/index/admin"
	install "shop/docs/plugins/install/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestThePanelsPlaceTheNoticeAtTheSidebarsStart(t *testing.T) {
	for name, panel := range map[string]func() *halogen.Panel[models.User]{"index": index.Panel, "install": install.Panel, "build": build.Panel} {
		t.Run(name, func(t *testing.T) {
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
				options.Packages = []laravel.Package{react.New(), panel()}
			}))
			admin := client.Create(factories.User)
			hooks := client.ActingAs(&admin).Get("/admin").AssertOK().Prop[[]map[string]any]("panel.renderHooks")
			if len(hooks) != 1 || hooks[0]["hook"] != string(schema.RenderHookSidebarNavStart) {
				t.Errorf("the notice renders at %v", hooks)
			}
		})
	}
}

func TestTheGeneratedPluginBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Plugins(plugins.StockAlerts{}))
}
