// Package tests holds the doctor's test of the Go edition's page "Console
// commands" (docs/go/reference/commands.md).
package tests

import (
	"testing"

	"shop/tests"
)

//#region reference/commands/17

func TestTheShopPassesTheDoctor(t *testing.T) {
	tests.New(t).Command("halogen:doctor --strict").AssertSuccessful()
}

//#endregion reference/commands/17
