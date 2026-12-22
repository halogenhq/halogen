// Package resources embeds The Forge's views and its wording of Halogen, laid out as the
// Rust Forge's resources directory is.
package resources

import (
	"embed"
	"io/fs"
)

//go:embed views
var files embed.FS

// Views are the views in resources/views.
var Views, _ = fs.Sub(files, "views")

// The Forge's wording of Halogen's messages for tenants, and what it calls the
// columns. CI copies them from the Rust Forge's resources/lang.
var (
	//go:embed lang/overrides/en.json
	OverridesEn []byte
	//go:embed lang/overrides/vi.json
	OverridesVi []byte
)
