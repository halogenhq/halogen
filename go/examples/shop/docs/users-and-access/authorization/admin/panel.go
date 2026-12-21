package admin

//#region users-and-access/authorization/4
import (
	"context"
	"slices"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// Panel keeps a team member whose email address isn't verified from
// changing the products.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).AuthorizeFunc(VerifiedCatalog)
}

// VerifiedCatalog denies the changes to the products to a team member whose
// email address isn't verified, and lets the policies decide the rest.
func VerifiedCatalog(_ context.Context, user *models.User, ability halogen.PolicyAbility) (*bool, error) {
	changes := []string{"ProductPolicy::create", "ProductPolicy::update", "ProductPolicy::delete"}
	if slices.Contains(changes, ability.Name) && user.EmailVerifiedAt == nil {
		return new(false), nil
	}

	return nil, nil
}

//#endregion users-and-access/authorization/4

var panels = halogen.For[models.User]()
