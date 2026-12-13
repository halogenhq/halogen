// Package tests holds the boot test of the Go edition's page "Diagnose a
// failed boot" (docs/go/reference/boot-errors.md).
package tests

//#region reference/boot-errors/2
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
}

//#endregion reference/boot-errors/2
