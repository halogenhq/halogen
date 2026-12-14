// Package configuration boots the panels of the Go edition's page "Panel
// configuration".
package configuration

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	minimal "shop/docs/panels/configuration/admin"
	files "shop/docs/panels/configuration/files"
	writes "shop/docs/panels/configuration/writes"
)

func TestThePanelsBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, minimal.Panel())
	halogentest.AssertPanelBoots(t, writes.Panel())
	halogentest.AssertPanelBoots(t, files.Panel())
}
