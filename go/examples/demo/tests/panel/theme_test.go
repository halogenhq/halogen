package panel

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestTheWayHomeWearsTheAnvilOfTheMagazinesLogo(t *testing.T) {
	client := tests.New(t)
	halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").
		Get("/admin/forge").
		AssertProp("panel.icons", map[string]any{"dashboardNavigationItem": "anvil"})
}

func TestThePanelShowsTheMagazinesBranding(t *testing.T) {
	tests.New(t).Get("/admin/login").AssertOK().
		AssertProp("panel.brandName", "The Forge").
		AssertProp("panel.brandLogo", "/logo.svg").
		AssertProp("panel.darkModeBrandLogo", "/logo-dark.svg").
		AssertProp("panel.brandLogoHeight", "2rem").
		AssertProp("panel.brandLogoCollapsed", "/logo-mark.svg")
}
