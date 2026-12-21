// Package tests holds the test of the page "Types, boot checks and request
// checks" (docs/getting-started/how-it-works.md).
package tests

//#region getting-started/how-it-works/type-safety-8
import (
	"testing"

	"shop/tests"
)

// TestThePanelBoots builds Shop as its tests do, which fails the test with
// every problem that the panel's Register finds.
func TestThePanelBoots(t *testing.T) {
	tests.New(t)
}

//#endregion getting-started/how-it-works/type-safety-8
