// Package admin holds the panel for "Save and share views".
package admin

//#region tables/saved-views/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/savedviews"

	"shop/models"
	"shop/policies"
)

// Panel keeps the team's views in the application's database.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		SavedViews(savedviews.New("saved_views"))
}

//#endregion tables/saved-views/3
