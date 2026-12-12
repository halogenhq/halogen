package admin_test

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/forms/drafts-and-autosave/admin"
)

func TestEachSampleBoots(t *testing.T) {
	if err := admin.Categories().Boot(); err != nil {
		t.Errorf("the categories don't boot: %v", err)
	}
	if err := admin.Products().Boot(); err != nil {
		t.Errorf("the products don't boot: %v", err)
	}
	halogentest.AssertPanelBoots(t, admin.Panel())
}
