// Package softtheme is the theme module of the Go edition's page "Load a
// custom theme" (docs/go/extending/themes.md).
package softtheme

//#region extending/themes/7
import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

//go:embed all:dist
var dist embed.FS

// New returns the Soft theme, which a panel layers with its ThemePreset.
func New() *halogen.Theme {
	// fs.Sub fails only on a path that isn't valid, which this one is.
	files, _ := fs.Sub(dist, "dist")

	return halogen.NewTheme("acme-halogen-soft-theme", 2, files).
		Density(schema.DensityCompact).
		Colors(halogen.NewColors().Primary("#7c3aed"))
}

//#endregion extending/themes/7
