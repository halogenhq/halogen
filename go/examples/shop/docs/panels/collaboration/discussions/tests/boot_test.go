package tests

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/docs/panels/collaboration/discussions/admin"
	mailed "shop/docs/panels/collaboration/discussions/mail"
	"shop/policies"
)

func TestDiscussionsNeedTheDatabaseNotifications(t *testing.T) {
	halogentest.AssertPanelBoots(t, mailed.Panel())
	err := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Discussions(admin.Discussions).Check()
	const want = "halogen: the admin panel's discussions notify through its database notifications: add DatabaseNotifications to the panel"
	if err == nil || !strings.HasSuffix(err.Error(), want) {
		t.Fatalf("the boot error is %v, want %s", err, want)
	}
}
