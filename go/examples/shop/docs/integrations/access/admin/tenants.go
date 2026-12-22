package admin

//#region integrations/access/only-tenants
import (
	"halogenhq.dev/halogen/ai"

	"shop/models"
)

// ReadOrdersOf lets a client read the orders of one store.
func ReadOrdersOf(store *models.Store) (ai.Grant, error) {
	return ai.NewGrant(ai.ScopeRead).Only("orders").OnlyTenants(store)
}

//#endregion integrations/access/only-tenants
