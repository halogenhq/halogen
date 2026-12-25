package tests

//#region reference/commands/17
import "testing"

func TestTheShopPassesTheDoctor(t *testing.T) {
	New(t).Command("halogen:doctor --strict").AssertSuccessful()
}

//#endregion reference/commands/17
