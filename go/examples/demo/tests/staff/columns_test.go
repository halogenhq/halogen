package staff

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestOnlyAdminsSeeWhatTheMagazinePaidEachWriter(t *testing.T) {
	client := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	contributor := member(t, client, models.RoleContributor)

	admin := as(client.Client.NewBrowser(), "admin").Get("/admin/forge/staff").AssertOK()
	halogentest.AssertTableColumnExists(t, admin, "posts_sum_fee")
	halogentest.AssertTableColumnExists(t, admin, "posts_avg_reading_time")
	for _, row := range admin.Prop[[]map[string]any]("records.data") {
		if fee, _ := row["posts_sum_fee"].(float64); row["id"] == float64(contributor.ID) && fee <= 0 {
			t.Errorf("the contributor's fees are %v, though the magazine pays for their posts", row["posts_sum_fee"])
		}
	}

	editor := as(client.Client.NewBrowser(), "editor").Get("/admin/forge/staff").AssertOK()
	halogentest.AssertTableColumnExists(t, editor, "posts_avg_reading_time")
	for _, row := range editor.Prop[[]map[string]any]("records.data") {
		if _, ok := row["posts_sum_fee"]; ok {
			t.Errorf("an editor's staff list sends what staff member %v was paid", row["id"])
		}
	}
}

func TestTheVerifiedFilterKeepsTheStaffWhoConfirmedTheirEmail(t *testing.T) {
	client := tests.New(t)
	admin := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "admin")

	list := admin.Get("/admin/forge/staff").AssertOK()
	halogentest.AssertTableFilterExists(t, list, "verified")
	for _, row := range admin.Get("/admin/forge/staff?filter[verified]=0").AssertOK().Prop[[]map[string]any]("records.data") {
		if row["email_verified_at"] != nil {
			t.Errorf("the unverified staff include %v, verified at %v", row["id"], row["email_verified_at"])
		}
	}
}
