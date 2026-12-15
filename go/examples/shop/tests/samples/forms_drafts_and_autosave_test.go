package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/forms/drafts-and-autosave/admin"
)

func TestEachSampleBoots(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Categories())
	halogentest.AssertResourceBoots(t, admin.Products())
	halogentest.AssertPanelBoots(t, admin.Panel())
}
