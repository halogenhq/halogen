package softtheme_test

//#region extending/themes/9
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/docs/extending/themes/softtheme"
)

func TestTheThemeConforms(t *testing.T) {
	halogentest.AssertThemeConforms(t, softtheme.New(), react.New())
}

//#endregion extending/themes/9
