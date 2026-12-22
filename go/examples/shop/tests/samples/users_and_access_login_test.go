package samples

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	limit "shop/docs/users-and-access/login/limit"
	timebox "shop/docs/users-and-access/login/timebox"
	"shop/policies"
)

func TestTheLoginPanelsBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, limit.Panel().Renderer(react.New()))
	halogentest.AssertPanelBoots(t, timebox.Panel().Renderer(react.New()))
}

func TestTheBootRefusesAnEmptyTimebox(t *testing.T) {
	err := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Timebox(0).Check()
	if err == nil || !strings.Contains(err.Error(), "isn't positive") {
		t.Errorf("the boot error is %v", err)
	}
}
