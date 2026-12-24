// Package admin holds the panel that marks its environment for
// docs/panels/appearance.md.
package admin

import (
	"go.laravel.com/config"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which marks every environment but a
// laptop's, and production in red.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/environment
		EnvironmentIndicatorFunc(func(environment config.Environment) *halogen.EnvironmentIndicator {
			switch environment {
			case config.Local:
				return nil
			case config.Production:
				return halogen.NewEnvironmentIndicator("Live").Color(schema.ColorDanger)
			default:
				return halogen.EnvironmentIndicatorOf(environment)
			}
		})
	//#endregion panels/branding/environment
}
