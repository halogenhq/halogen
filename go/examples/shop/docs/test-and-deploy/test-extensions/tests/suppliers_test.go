package tests

import (
	"os"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	maintenancebanner "shop/docs/extending/build-a-plugin/banner"
	"shop/models"
	"shop/policies"
)

//#region test-and-deploy/test-extensions/2

func TestTheBannerConformsInTheSuppliersPanel(t *testing.T) {
	panel := halogen.NewPanel("suppliers", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(maintenancebanner.New[models.User]())

	halogentest.AssertPluginConforms(t, panel, "maintenance-banner", os.DirFS("../../../../resources/js/halogen"))
}

//#endregion test-and-deploy/test-extensions/2
