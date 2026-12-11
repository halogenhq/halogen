// Package admin is the panel that halogen:install writes, as the Go
// edition's page "Install Halogen" (docs/go/getting-started/installation.md)
// shows it.
package admin

//#region getting-started/installation/4
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/config"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
)

// Panel returns the admin panel at /admin, which react draws.
// List it in Packages in bootstrap/app.go, after react.New().
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", viewPanel()).
		Renderer(react.New())
}

// viewPanel lets signed-in users in while the application runs locally or
// in its tests, and nobody in any other environment. Replace it with the
// application's own rule, such as an admin role, before deploying.
func viewPanel() auth.Ability[models.User] {
	return func(ctx context.Context, _ *models.User) error {
		switch config.From(ctx).App.Env {
		case config.Local, config.Testing:
			return nil
		default:
			return auth.Deny("The admin panel admits nobody outside local development and tests until the application sets its access rule.")
		}
	}
}

//#endregion getting-started/installation/4
