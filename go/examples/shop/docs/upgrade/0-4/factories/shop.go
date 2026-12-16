// Package factories holds the factory of "Upgrade to 0.4 from 0.3" (docs/go/upgrade/0-4.md).
package factories

import "shop/database/factories"

// Order and Product are the shop's own.
var (
	Order   = factories.Order
	Product = factories.Product
)
