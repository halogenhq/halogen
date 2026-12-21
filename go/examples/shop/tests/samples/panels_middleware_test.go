package samples

import (
	"strings"
	"testing"

	"shop/database/factories"
	timed "shop/docs/panels/index/middleware/admin"
	cached "shop/docs/panels/index/middleware/cache"
)

func TestThePanelTimesItsLoginPageAndItsMembersPages(t *testing.T) {
	c := client(t, timed.Panel())
	admin := c.Create(factories.User)
	for _, page := range []string{"/admin/login"} {
		if timing := c.Client.NewBrowser().Get(page).AssertOK().Header.Get("Server-Timing"); !strings.HasPrefix(timing, "app;dur=") {
			t.Errorf("%s has the Server-Timing %q", page, timing)
		}
	}
	if timing := c.ActingAs(&admin).Get("/admin").AssertOK().Header.Get("Server-Timing"); !strings.HasPrefix(timing, "app;dur=") {
		t.Errorf("the dashboard has the Server-Timing %q", timing)
	}
}

func TestGuestsRevalidateAndMembersStoreNothing(t *testing.T) {
	c := client(t, cached.Panel())
	admin := c.Create(factories.User)
	c.Client.NewBrowser().Get("/admin/login").AssertOK().AssertHeaderContains("Cache-Control", "no-cache")
	c.ActingAs(&admin).Get("/admin").AssertOK().AssertHeaderContains("Cache-Control", "no-store")
}
