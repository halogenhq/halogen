// Package parity is builder parity in Go (D62). Each file of the schema
// corpus that Go builds has a declaration here, keyed by the file's path under
// conformance/corpus, which builds the builder's part of each of its cases
// with Go's builders: the form, infolist, resource, dashboard and widget data
// that the case holds. The expected values are the frozen file's, which come
// from the contract and its rules, never from one language's output. Go's
// accepted differences are its entries of conformance/parity/accepted.json,
// each of which replaces values at its JSON pointers and says why in its note.
//
// Every file of the corpus is built here or listed for Go in
// conformance/parity/known-missing.json, with the phase that will build it.
package parity

import (
	"path/filepath"
	"testing"

	"halogenhq.dev/halogen/halogentest"
)

// conformance is the repository's neutral test data, read where it lives.
var conformance = filepath.Join("..", "..", "..", "conformance")

func TestEveryFileOfTheCorpusIsBuiltOrKnownMissing(t *testing.T) {
	halogentest.ReadParity(t, conformance).AssertCoverage(t, declarations)
}

func TestTheBuildersBuildEveryCaseOfTheCorpus(t *testing.T) {
	halogentest.ReadParity(t, conformance).AssertBuilds(t, declarations)
}
