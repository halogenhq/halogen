package panel

import (
	"testing"

	"halogenhq.dev/halogen"

	"demo/models"
	"demo/tests"
)

// The panel's own abilities take grants as its resources' do: the Activity
// page, which the policy opens to the admins and the board, opens to an
// editor whom a grant lets in and closes to an admin whom one keeps out.
func TestAGrantOpensThePanelsActivityPage(t *testing.T) {
	client := tests.Granting(t, func(user *models.User, ability halogen.PolicyAbility) *bool {
		if ability.Name != "AdminPolicy::view_activity" {
			return nil
		}
		return new(user.Role == models.RoleEditor)
	})

	tests.As(t, client, models.RoleEditor).Get("/admin/forge/activity").AssertOK()
	tests.As(t, client, models.RoleAdmin).Get("/admin/forge/activity").AssertForbidden()
}
