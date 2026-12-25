package tests

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/getting-started/tutorial/admin"
)

//#region getting-started/tutorial-ship/tests-1

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
}

//#endregion getting-started/tutorial-ship/tests-1
