// Package bootstrap registers the tutorial's panel and console commands.
package bootstrap

import (
	laravel "go.laravel.com"

	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/react"

	"shop/docs/tutorial/set-up/admin"
	"shop/models"
)

// Register adds the panel to the starter application's options.
func Register(options *laravel.Options) {
	//#region tutorial/set-up/6
	panel := admin.Panel()
	options.Packages = append(options.Packages, react.New(), panel)
	options.Commands = append(options.Commands, console.Commands[models.User](panel)...)
	//#endregion tutorial/set-up/6
}
