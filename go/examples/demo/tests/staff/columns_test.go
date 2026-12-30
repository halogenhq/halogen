package staff

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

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
