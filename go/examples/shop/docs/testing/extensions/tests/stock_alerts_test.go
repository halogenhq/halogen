// Package tests holds the tests of the Go edition's page "Test server
// extensions and stores" (docs/go/testing/extensions.md) that run on Shop.
package tests

//#region testing/extensions/1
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

//#endregion testing/extensions/1
