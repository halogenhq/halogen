package staff

import (
	"strconv"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func accessOf(member *models.User) string {
	return "/admin/forge/staff/" + strconv.FormatInt(member.ID, 10) + "/access"
}

// Staff → Access lists every check that a role's grants can answer, beside
// the policies' own, under what it guards: the panel's, a record page's
// VisibleFor, a column's VisibleFor, an action's own Authorize and the
// optional abilities of a resource's policy.
func TestTheAccessPageListsEachKindOfCheck(t *testing.T) {
	client := tests.New(t)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	abilities := tests.As(t, client, models.RoleAdmin).Get(accessOf(author)).AssertOK().Prop[map[string]string]("record.abilities")
	for ability, answer := range map[string]string{
		"The Forge · AdminPolicy::view_activity":   "Denied",
		"The Forge · AdminPolicy::export_activity": "Denied",
		"posts · PostPolicy::view_fee":             "Denied",
		"posts · PostPolicy::create":               "Allowed",
		"posts · Feature::authorize":               "Depends on the record",
		"posts · PostPolicy::share_views":          "Denied",
		"posts · PostPolicy::discuss":              "Depends on the record",
		"staff · UserPolicy::view_access":          "Depends on the record",
		"staff · UserPolicy::revoke_ai_access":     "Depends on the record",
	} {
		if got, ok := abilities[ability]; !ok || got != answer {
			t.Errorf("the page says %q of %s, want %q", got, ability, answer)
		}
	}
}

// A record page's own VisibleFor takes the grants: the Access page, which
// the policy keeps for the admins, opens to an editor whom a grant lets in
// and closes to an admin whom one keeps out.
func TestAGrantOpensAColleaguesAccessPage(t *testing.T) {
	client := tests.Granting(t, func(user *models.User, ability halogen.PolicyAbility) *bool {
		if ability.Name != "UserPolicy::view_access" || !ability.TakesRecord {
			return nil
		}
		return new(user.Role == models.RoleEditor)
	})
	author := tests.Staff(t, client.Context(), models.RoleAuthor)

	// The editor reads the panel in Vietnamese.
	crumbs := tests.As(t, client, models.RoleEditor).Get(accessOf(author)).AssertOK().Prop[[]schema.Breadcrumb]("breadcrumbs")
	if len(crumbs) != 3 || crumbs[2].Title != "Quyền hạn" {
		t.Errorf("the breadcrumbs are %+v", crumbs)
	}
	tests.As(t, client, models.RoleAdmin).Get(accessOf(author)).AssertForbidden()
}
