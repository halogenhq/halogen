// Package login boots the panels of the Go edition's page "Configure login".
package login

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	limit "shop/docs/users-and-access/login/limit"
	timebox "shop/docs/users-and-access/login/timebox"
	"shop/models"
	"shop/policies"
)

func TestThePanelsBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, limit.Panel().Renderer(react.New()))
	halogentest.AssertPanelBoots(t, timebox.Panel().Renderer(react.New()))
}

func TestTheBootRefusesASlugOfTwoSegmentsAndAnEmptyTimebox(t *testing.T) {
	for _, tc := range []struct {
		panel *halogen.Panel[models.User]
		want  string
	}{
		{halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).LoginRouteSlug("sign/in"), "isn't one path segment"},
		{halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Timebox(0), "isn't positive"},
	} {
		err := tc.panel.Check()
		if err == nil || !strings.Contains(err.Error(), tc.want) {
			t.Errorf("the boot error %v doesn't say %q", err, tc.want)
		}
		t.Log(err)
	}
}
