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
