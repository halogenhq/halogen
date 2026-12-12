// Package tests checks Shop's panel and the panels of the Go edition's pages
// "Colors" (docs/go/panels/colors.md) and "Icons" (docs/go/panels/icons.md),
// which Shop doesn't register.
package tests

//#region panels/colors/8
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
}

//#endregion panels/colors/8
