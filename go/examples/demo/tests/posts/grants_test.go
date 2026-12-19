package posts

import (
	"slices"
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// A role's grants turn the abilities that the posts' pages ask by name: a
// column's VisibleFor, an action's own Authorize and the policy's optional
// ShareViews. Each grant here reverses what the policy says of the role.
func TestARolesGrantsAnswerTheAbilitiesThatThePostsAsk(t *testing.T) {
	grants := map[models.Role]map[string]bool{
		models.RoleAdmin:  {"PostPolicy::view_fee": false},
		models.RoleEditor: {"PostPolicy::view_fee": true, "Feature::authorize": false, "PostPolicy::share_views": false},
		models.RoleAuthor: {"Feature::authorize": true, "PostPolicy::share_views": true},
	}
	client := tests.Granting(t, func(user *models.User, ability halogen.PolicyAbility) *bool {
		if granted, ok := grants[user.Role][ability.Name]; ok {
			return &granted
		}
		return nil
	})
	hasFee := func(role models.Role) bool {
		columns := tests.As(t, client, role).Get("/admin/forge/posts").AssertOK().Prop[[]map[string]any]("resource.table.columns")
		return slices.ContainsFunc(columns, func(column map[string]any) bool { return column["name"] == "fee" })
	}
	if hasFee(models.RoleAdmin) || !hasFee(models.RoleEditor) {
		t.Error("the fee column follows the policy, not the grants")
	}

	for role, shares := range map[models.Role]bool{models.RoleEditor: false, models.RoleAuthor: true} {
		if got := halogentest.SavedViews(t, tests.As(t, client, role).Get("/admin/forge/posts").AssertOK()).CanShare; got != shares {
			t.Errorf("a grant lets the %s share their views: %v, want %v", role, got, shares)
		}
	}

	ctx := client.Context()
	post := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: tests.Staff(t, ctx, models.RoleAuthor).ID, Title: "An author's published post", Published: true}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	record := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	halogentest.CallAction(tests.As(t, client, models.RoleEditor), record, "feature", nil).AssertForbidden()
	halogentest.CallAction(tests.As(t, client, models.RoleAuthor).From("/admin/forge/posts"), record, "feature", nil).AssertOK()
	if !client.Find[models.Post](post.ID).Featured {
		t.Error("the author whom a grant lets feature posts didn't")
	}
}
