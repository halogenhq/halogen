package tests

//#region testing/smoke-tests/5
import (
	"testing"

	"shop/tests"
)

func TestTheDoctorFindsNothing(t *testing.T) {
	tests.New(t).Command("halogen:doctor --strict").AssertSuccessful()
}

//#endregion testing/smoke-tests/5
