// Package posts tests the posts of The Forge in Go where the Go edition
// alone shows them.
package posts

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// field is a field of a page's form, as the resource prop sends it.
type field struct {
	Name     string `json:"name"`
	ReadOnly bool   `json:"readOnly"`
}

func TestAContributorsFormLeavesOutWhatTheirAbilitiesHideAndLocksWhatTheyMayNotChange(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	fields := func(role string) (map[string]bool, map[string]any) {
		page := actAs(client.Client.NewBrowser(), role).Get("/admin/forge/posts/2/edit").AssertInertia("Halogen/Resources/Edit")
		readOnly := map[string]bool{}
		for _, field := range page.Prop[[]field]("resource.form.components") {
			readOnly[field.Name] = readOnly[field.Name] || field.ReadOnly
		}
		return readOnly, page.Prop[map[string]any]("record")
	}

	contributor, record := fields("contributor")
	for _, hidden := range []string{"fee", "featured"} {
		if _, shown := contributor[hidden]; shown {
			t.Errorf("the contributor's form shows %s", hidden)
		}
		if _, sent := record[hidden]; sent {
			t.Errorf("the contributor's record holds %s", hidden)
		}
	}
	for _, locked := range []string{"published", "published_at", "category_id", "subcategory_id"} {
		if !contributor[locked] {
			t.Errorf("the contributor may change %s", locked)
		}
	}

	admin, record := fields("admin")
	for _, name := range []string{"fee", "featured", "published", "category_id"} {
		if locked, shown := admin[name]; !shown || locked {
			t.Errorf("the admin's form shows %s %v, read-only %v", name, shown, locked)
		}
	}
	if record["fee"] != float64(2000000) {
		t.Errorf("the admin's record holds the fee %v", record["fee"])
	}
}
