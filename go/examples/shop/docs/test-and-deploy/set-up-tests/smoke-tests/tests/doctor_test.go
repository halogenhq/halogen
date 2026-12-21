package tests

//#region test-and-deploy/set-up-tests/smoke-tests-5
import (
	"testing"

	"shop/tests"
)

func TestTheDoctorFindsNothing(t *testing.T) {
	tests.New(t).Command("halogen:doctor --strict").AssertSuccessful()
}

//#endregion test-and-deploy/set-up-tests/smoke-tests-5
