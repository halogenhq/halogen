package tests

//#region tutorial/tests/1
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/tutorial/admin"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
}

//#endregion tutorial/tests/1
