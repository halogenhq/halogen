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

// Vietnamese is the Vietnamese message of each of Halogen's, which the admin
// panel and the contributors' portal speak.
//
//go:embed lang/halogen/vi.json
var Vietnamese []byte

// English is Halogen's English messages that the admin panel and the
// contributors' portal word otherwise, such as a publication for a tenant.
//
//go:embed lang/halogen/en.json
var English []byte

// The Forge's own catalogs in English and Vietnamese: the newsroom's words,
// the contributors' portal's and those of the magazine's records. Like
// Vietnamese, they are CI's copies of the Rust edition's resources/lang.
var (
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
)
