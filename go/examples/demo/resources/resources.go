// Package resources embeds The Forge's views and its catalogs, laid out as the
// Rust edition's resources directory is.
package resources

import (
	"embed"
	"io/fs"
)

//go:embed views
var files embed.FS

// Views are the views in resources/views.
var Views, _ = fs.Sub(files, "views")

// The Forge's wording for tenants and column names, its own catalogs and its
// wording of a plugin's. CI copies them from the Rust edition's resources/lang.
var (
	//go:embed lang/overrides/en.json
	OverridesEn []byte
	//go:embed lang/overrides/vi.json
	OverridesVi []byte
	//go:embed lang/newsroom/en.json
	NewsroomEn []byte
	//go:embed lang/newsroom/vi.json
	NewsroomVi []byte
	//go:embed lang/portal/en.json
	PortalEn []byte
	//go:embed lang/portal/vi.json
	PortalVi []byte
	//go:embed lang/records/en.json
	RecordsEn []byte
	//go:embed lang/records/vi.json
	RecordsVi []byte
	//go:embed lang/vendor/redirects/vi.json
	RedirectsVi []byte
)
