// Package lang holds Halogen's catalogs: every text that a panel shows, by its key, in each locale
// that Halogen ships. en.json is CI's copy of @halogenhq/core's lang/en.json, which the module
// embeds because a Go module carries no file outside its directory.
package lang

import _ "embed"

//go:embed en.json
var en []byte

// English returns the en catalog, a JSON object of each text by its key.
func English() []byte {
	return en
}
