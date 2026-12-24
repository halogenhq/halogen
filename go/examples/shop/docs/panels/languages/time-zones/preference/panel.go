// Package admin holds the panel on each member's own time zone for
// docs/panels/languages.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel on each member's own time zone, or else on
// New York time.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/languages/time-zones-2
		Timezone("America/New_York").
		TimezoneFunc(func(user *models.User) string {
			if user.Timezone == nil {
				return ""
			}
			return *user.Timezone
		})
	//#endregion panels/languages/time-zones-2
}
