package forge

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
)

func TestTheHouseStyleConforms(t *testing.T) {
	halogentest.AssertThemeConforms(t, Theme(), react.New())
}
