package samples

import (
	"slices"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	access "shop/docs/integrations/access/admin"
	"shop/docs/integrations/access/policies"
	"shop/models"
)

func TestAShopTokenReadsTheOrdersAndTheProductsForAMonthAtMost(t *testing.T) {
	client := client(t, admin.ForProducts(access.Panel()))
	ctx := client.Context()
	user := client.Find[models.User](1)
	plain := halogentest.CreateAccessToken(t, client, "admin", &user, ai.TokenOptions{Grant: access.ReadOrders()})
	if !strings.HasPrefix(plain, "shop_") {
		t.Error("the token doesn't start with shop_")
	}

	token, err := access.AccessTokens.Authenticate(ctx, "/admin", plain)
	if err != nil || token == nil {
		t.Fatalf("the token authenticates nobody: %v", err)
	}
	if token.Grant.String() != "read:orders read:products" {
		t.Errorf("the token may %s", token.Grant)
	}
	if lasts := token.ExpiresAt.Sub(token.CreatedAt); lasts != 30*24*time.Hour {
		t.Errorf("the token lasts %s", lasts)
	}
	_, err = access.AccessTokens.Create(ctx, "/admin", user.AuthIdentifier(), ai.TokenOptions{Name: "Script", Grant: access.ReadOrders(), ExpiresIn: 90 * 24 * time.Hour})
	if err == nil {
		t.Error("the store creates a token that outlives a month")
	}
}

func TestTheProfileOffersAWeekAndAMonthUnderShopsLimit(t *testing.T) {
	panel := admin.ForProducts(access.Panel()).Profile(admin.ProfilePage())
	client := client(t, panel)
	user := client.Find[models.User](1)

	state := halogentest.ReadAIAccess(t, client.ActingAs(&user).Get("/admin/profile").AssertOK())
	if state.NewToken == nil || !slices.Equal(state.NewToken.ExpiresInDays, []int{7, 30}) {
		t.Errorf("the profile offers %+v", state.NewToken)
	}
}

func TestOnlyAnAdminRevokesAColleaguesAIAccess(t *testing.T) {
	member := &models.User{ID: 2, Role: models.RoleStaff}
	for role, allowed := range map[models.Role]bool{models.RoleAdmin: true, models.RoleStaff: false} {
		if err := policies.RevokeAIAccess(member)(t.Context(), &models.User{ID: 1, Role: role}); (err == nil) != allowed {
			t.Errorf("a member of the role %s gets %v", role, err)
		}
	}
}
