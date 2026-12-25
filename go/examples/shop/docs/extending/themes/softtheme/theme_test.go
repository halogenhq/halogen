package softtheme_test

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/docs/extending/themes/softtheme"
)

//#region extending/themes/9

func TestTheThemeConforms(t *testing.T) {
	halogentest.AssertThemeConforms(t, softtheme.New(), react.New())
}

//#endregion extending/themes/9
