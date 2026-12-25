package admin

//#region integrations/http-api/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"

	"shop/models"
)

// WithAPI lets the team's scripts call the panel at /admin/api with an access
// token.
func WithAPI(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.AccessTokens(AccessTokens).API(api.New())
}

//#endregion integrations/http-api/1
