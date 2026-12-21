// Package tests holds the examples for docs/test-and-deploy/test-extensions.md.
package tests

//#region test-and-deploy/test-extensions/1
import (
	"os"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin/plugins"
	"shop/policies"
)

func TestStockAlertsConformsAsThePluginComes(t *testing.T) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(plugins.New())

	halogentest.AssertPluginConforms(t, panel, "stock-alerts", os.DirFS("../../../../resources/js/halogen"))
}

//#endregion test-and-deploy/test-extensions/1
