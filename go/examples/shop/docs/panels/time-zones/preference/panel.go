// Package admin holds the panel on each member's own time zone of the Go
// edition's page "Configure time zones and formatting"
// (docs/go/panels/time-zones.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

//#region panels/time-zones/2

// Panel returns the shop's panel on each member's own time zone, or else on
// New York time.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Timezone("America/New_York").
		TimezoneFunc(func(user *models.User) string {
			if user.Timezone == nil {
				return ""
			}
			return *user.Timezone
		})
}

//#endregion panels/time-zones/2
