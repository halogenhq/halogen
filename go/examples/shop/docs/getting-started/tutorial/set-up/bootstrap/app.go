// Package bootstrap registers the tutorial's panel and Halogen's commands.
package bootstrap

import (
	laravel "go.laravel.com"

	"halogenhq.dev/halogen/console"

	"shop/docs/getting-started/tutorial/set-up/admin"
	"shop/models"
)

// Register adds the panel to the starter application's options.
func Register(options *laravel.Options) {
	//#region getting-started/tutorial/set-up-6
	options.Packages = append(options.Packages, console.New[models.User](), admin.Panel())
	//#endregion getting-started/tutorial/set-up-6
}
