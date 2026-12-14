package admin

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, Panel())
}
