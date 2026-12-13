// Package plugins boots the panels of the plugin pages' examples.
package plugins

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	build "shop/docs/plugins/build/admin"
	"shop/docs/plugins/build/plugins"
	index "shop/docs/plugins/index/admin"
	install "shop/docs/plugins/install/admin"
	"shop/models"
	"shop/policies"
)

func TestThePanelsPlaceTheNoticeAtTheSidebarsStart(t *testing.T) {
	for _, panel := range []*halogen.Panel[models.User]{index.Panel(), install.Panel(), build.Panel()} {
		halogentest.AssertPanelBoots(t, panel)
		hooks := panel.InstalledPlugins()[0].RenderHooks
		if len(hooks) != 1 || hooks[0].Hook != schema.RenderHookSidebarNavStart {
			t.Errorf("the notice renders at %v", hooks)
		}
	}
}

func TestTheGeneratedPluginBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Plugins(plugins.StockAlerts{}))
}
