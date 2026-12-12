// Package admin holds the panel whose home is the orders list, of the Go
// edition's page "Build a dashboard" (docs/go/widgets/dashboards.md).
package admin

//#region widgets/dashboards/9
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose home is the orders list, with the
// lines that each order holds.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		HomeURLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return Orders().IndexURL(ctx)
		}).
		Resources(Orders(), OrderItems())
}

//#endregion widgets/dashboards/9
