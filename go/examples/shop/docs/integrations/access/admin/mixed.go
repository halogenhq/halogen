package admin

//#region integrations/access/mixed-scopes
import "halogenhq.dev/halogen/ai"

// WarehouseGrant reads every resource and writes the orders alone.
func WarehouseGrant() ai.Grant {
	return ai.GrantOf(
		ai.ResourceScope{Scope: ai.ScopeRead},
		ai.ResourceScope{Scope: ai.ScopeWrite, Resource: "orders"},
	)
}

//#endregion integrations/access/mixed-scopes
