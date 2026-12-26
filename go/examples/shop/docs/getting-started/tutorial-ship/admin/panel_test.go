package admin

//#region getting-started/tutorial-ship/tests-1
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, Panel())
}

//#endregion getting-started/tutorial-ship/tests-1
