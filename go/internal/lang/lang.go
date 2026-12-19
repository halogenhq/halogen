// Package lang embeds Halogen's catalogs. CI copies them from @halogenhq/core
// because a Go module carries no file outside its directory.
package lang

import _ "embed"

//go:embed en.json
var en []byte

//go:embed vi.json
var vi []byte

// English returns the en catalog, a JSON object of each text by its key.
func English() []byte {
	return en
}

// Vietnamese returns the vi catalog, a JSON object of each text by its key.
func Vietnamese() []byte {
	return vi
}
