package tests

//#region test-and-deploy/set-up-tests/smoke-tests-3
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
}

//#endregion test-and-deploy/set-up-tests/smoke-tests-3
