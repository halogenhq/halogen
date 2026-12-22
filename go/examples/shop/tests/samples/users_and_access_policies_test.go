package samples

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	orderpolicies "shop/docs/users-and-access/policies/admin"
	"shop/models"
	"shop/policies"
)

func TestOnlyOpenOrdersTakeCommentsAndOnlyAdminsModerate(t *testing.T) {
	policy := orderpolicies.DiscussedOrderPolicy()
	panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).Discussions(discussions.New[models.User]("halogen_discussion_messages")).
		Resources(admin.Orders().Policy(policy).Discussions(), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
	halogentest.AssertPanelBoots(t, panel)
	staff := &models.User{Role: models.RoleStaff}
	manager := &models.User{Role: models.RoleAdmin}
	order := &models.Order{Status: models.OrderStatusProcessing}
	if err := policy.Discuss(order)(t.Context(), staff); err != nil {
		t.Fatal(err)
	}
	order.Status = models.OrderStatusShipped
	if policy.Discuss(order)(t.Context(), manager) == nil {
		t.Fatal("shipped orders must stay closed")
	}
	if policy.ModerateDiscussion(order)(t.Context(), staff) == nil {
		t.Fatal("staff cannot moderate")
	}
	if err := policy.ModerateDiscussion(order)(t.Context(), manager); err != nil {
		t.Fatal(err)
	}
}
