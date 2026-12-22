package tests

//#region test-and-deploy/test-extensions/7
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
)

func TestTheRendererKeepsTheContract(t *testing.T) {
	halogentest.AssertRendererConforms(t, react.New())
}

//#endregion test-and-deploy/test-extensions/7
