// Package forge is The Forge's house style: the theme that the magazine's
// newsroom and its contributors' portal layer over their renderer's
// stylesheet. Its stylesheet is the Rust edition's, whose theme crate,
// rust/examples/demo/themes/forge, checks it against the theme contract.
package forge

import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"
)

//go:embed all:dist
var dist embed.FS

// Theme returns the house style, whose files a panel serves at
// /vendor/forge-theme/.
func Theme() *halogen.Theme {
	// fs.Sub fails only on a path that isn't valid, which this one is.
	files, _ := fs.Sub(dist, "dist")

	return halogen.NewTheme("forge-theme", 1, files)
}
