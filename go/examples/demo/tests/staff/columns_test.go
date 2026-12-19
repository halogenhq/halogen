package staff

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestOnlyAdminsSeeWhatTheMagazinePaidEachWriter(t *testing.T) {
	client := tests.New(t)
	contributor := tests.Staff(t, client.Context(), models.RoleContributor)

	admin := tests.As(t, client, models.RoleAdmin).Get("/admin/forge/staff").AssertOK()
	halogentest.ReadList(t, admin).
		AssertTableColumnExists("posts_sum_fee").
		AssertTableColumnExists("posts_avg_reading_time")
	for _, row := range admin.Prop[[]map[string]any]("records.data") {
		if fee, _ := row["posts_sum_fee"].(float64); row["id"] == float64(contributor.ID) && fee <= 0 {
			t.Errorf("the contributor's fees are %v, though the magazine pays for their posts", row["posts_sum_fee"])
		}
	}

	editor := tests.As(t, client, models.RoleEditor).Get("/admin/forge/staff").AssertOK()
	halogentest.ReadList(t, editor).AssertTableColumnExists("posts_avg_reading_time")
	for _, row := range editor.Prop[[]map[string]any]("records.data") {
		if _, ok := row["posts_sum_fee"]; ok {
			t.Errorf("an editor's staff list sends what staff member %v was paid", row["id"])
		}
	}
}

func TestTheVerifiedFilterKeepsTheStaffWhoConfirmedTheirEmail(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)

	list := admin.Get("/admin/forge/staff").AssertOK()
	halogentest.ReadList(t, list).AssertTableFilterExists("verified")
	for _, row := range admin.Get("/admin/forge/staff?filter[verified]=0").AssertOK().Prop[[]map[string]any]("records.data") {
		if row["email_verified_at"] != nil {
			t.Errorf("the unverified staff include %v, verified at %v", row["id"], row["email_verified_at"])
		}
	}
}

// No column of the list takes a place on the card, so the portrait takes the
// image's by default.
func TestEachMembersCardLeadsWithTheirPortrait(t *testing.T) {
	client := tests.New(t)

	tests.As(t, client, models.RoleAdmin).Get("/admin/forge/staff").AssertOK().
		AssertProp("resource.table.columns.0.name", "avatar").
		AssertProp("resource.table.columns.0.card", "image").
		AssertProp("resource.table.columns.1.card", "title")
}
