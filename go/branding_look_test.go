package halogen

import (
	"strings"
	"testing"
)

func TestColorsSetEveryTokenOfTheirColorInBothModes(t *testing.T) {
	look := panelLook[struct{}]{colors: NewColors().Primary("#3654d5").Register("teal", "#0d9488")}
	css := look.css()
	for _, token := range []string{"--primary:#", "--primary-foreground:#", "--primary-hover:#", "--primary-subtle:#", "--primary-text:#", "--ring:#", "--chart-1:#", "--custom-teal-text:#"} {
		root, dark, _ := strings.Cut(css, ".dark{")
		if !strings.Contains(root, token) || !strings.Contains(dark, token) {
			t.Errorf("the rules don't set %s in both modes: %s", token, css)
		}
	}
	if !strings.Contains(css, ".custom-color-teal{--tone:var(--custom-teal);") {
		t.Errorf("the registered color has no tone: %s", css)
	}
}
