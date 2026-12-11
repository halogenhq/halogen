package schema

import (
	"embed"
	"io/fs"
)

// ContractBase is the URI that the contract's files are registered under, which names them and
// fetches nothing: a validator loads each file as ContractBase joined with its name, and a definition
// is referenced as ContractBase + "pages.schema.json#/$defs/ResourcesIndexProps".
const ContractBase = "https://halogenhq.dev/contract/v1/"

//go:embed contract/v1/*.schema.json
var contract embed.FS

// Contract returns the contract's files, version 1, by their names, such as pages.schema.json: the
// JSON Schema 2020-12 files of the repository's contract/v1, which the module carries in its own
// contract directory, since Go's embed can't read outside the module. CI fails when the copy
// differs.
func Contract() fs.FS {
	files, err := fs.Sub(contract, "contract/v1")
	if err != nil {
		panic(err)
	}

	return files
}
