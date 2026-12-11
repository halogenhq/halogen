// Package tests holds the test of the Go edition's page "Types, boot checks
// and request checks" (docs/go/concepts/type-safety.md).
package tests

//#region concepts/type-safety/8
import (
	"testing"

	"shop/tests"
)

// TestThePanelBoots builds Shop as its tests do, which fails the test with
// every problem that the panel's Register finds.
func TestThePanelBoots(t *testing.T) {
	tests.New(t)
}

//#endregion concepts/type-safety/8
