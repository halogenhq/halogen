package admin

//#region integrations/access/3
import "halogenhq.dev/halogen/ai"

// ReadOrders lets a client read the orders and the products, and nothing
// else.
func ReadOrders() ai.Grant {
	return ai.NewGrant(ai.ScopeRead).Only("orders", "products")
}

//#endregion integrations/access/3
