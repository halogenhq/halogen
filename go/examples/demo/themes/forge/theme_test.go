package forge

import (
	"os"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
)

func TestTheHouseStyleConforms(t *testing.T) {
	halogentest.AssertThemeConforms(t, Theme(), react.New())
}

func TestTheStylesheetIsTheRustEditions(t *testing.T) {
	want, err := os.ReadFile("../../../../../rust/examples/demo/themes/forge/dist/theme.css")
	if err != nil {
		t.Fatal(err)
	}
	if css, err := dist.ReadFile("dist/theme.css"); err != nil || string(css) != string(want) {
		t.Errorf("copy rust/examples/demo/themes/forge/dist/theme.css to go/examples/demo/themes/forge/dist/theme.css: %v", err)
	}
}
