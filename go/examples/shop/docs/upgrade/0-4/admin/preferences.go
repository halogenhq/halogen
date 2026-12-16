package admin

//#region upgrade/0-4/precognitive-endpoint
import (
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
)

// WithPreferences adds the endpoint of the page where members change their name, which validates it as they type.
func WithPreferences(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.AuthenticatedRoutes(func(route *routing.Router) {
		route.Put("/preferences", updatePreferences).Name("preferences.update").Precognitive()
	})
}

func updatePreferences(r *web.Request) *web.Response {
	var input struct {
		Name string `json:"name"`
	}
	// A Precognition request stops here, whether the name is valid or not.
	if err := r.ValidateInto(&input, rule.Field(&input.Name, rule.Required, rule.Max(255))); err != nil {
		return web.Fail(err)
	}
	if err := model.Update(r, auth.User[models.User](r), db.Values{"name": input.Name}); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

//#endregion upgrade/0-4/precognitive-endpoint
