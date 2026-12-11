// Package parity is builder parity in Go (D62). Each case of
// conformance/parity/cases.json names a declaration, which
// declarations_test.go builds with Go's builders, and a frozen file of the
// schema corpus, whose cases the declaration must build exactly. The expected
// values are the file's, which come from the contract and its rules, never
// from one language's output. An accepted difference is the case's go field,
// which replaces the values at its JSON pointers and says why in its note.
//
// Every case is built here or listed for Go in
// conformance/parity/known-missing.json, with the phase that will build it.
package parity

import (
	"path/filepath"
	"testing"

	"halogenhq.dev/halogen/halogentest"
)

// conformance is the repository's neutral test data, read where it lives.
var conformance = filepath.Join("..", "..", "..", "conformance")

func TestEveryCaseIsBuiltOrKnownMissing(t *testing.T) {
	halogentest.ReadParity(t, conformance).AssertCoverage(t, declarations)
}

func TestTheBuildersBuildEveryCaseOfTheCorpus(t *testing.T) {
	halogentest.ReadParity(t, conformance).AssertBuilds(t, declarations)
}
