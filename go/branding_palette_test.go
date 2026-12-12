package halogen

import (
	"strings"
	"testing"
)

func TestBrandColorsParseAsAnyOpaqueCSSColor(t *testing.T) {
	for _, cobalt := range []string{"#3654d5", "rgb(54 84 213)", "rgb(54, 84, 213)", "oklch(0.505 0.2 268)"} {
		brand, ok := parseBrandColor(cobalt)
		if !ok {
			t.Fatalf("%s isn't a brand color", cobalt)
		}
		if got := toRGB(brand); got.String() != "#3654d5" {
			t.Errorf("%s is %s", cobalt, got)
		}
	}
	for _, invalid := range []string{"", "cobalt", "#12345", "transparent", "#3654d580", "rgb(54 84 213 / 50%)"} {
		if _, ok := parseBrandColor(invalid); ok {
			t.Errorf("%q is a brand color", invalid)
		}
	}
}

func TestEveryBrandColorDerivesShadesThatPass(t *testing.T) {
	for _, color := range []string{"#3654d5", "#facc15", "#16a34a", "#dc2626", "#0891b2", "#9333ea", "#888888", "#f5f5f5", "#111111", "#ff00ff", "#00ff00", "gold", "oklch(0.7 0.4 150)"} {
		brand, ok := parseBrandColor(color)
		if !ok {
			t.Fatalf("%s isn't a brand color", color)
		}
		derived := derivePalette(brand)
		for _, theme := range []struct {
			theme  paletteTheme
			shades shades
		}{{lightTheme, derived.light}, {darkTheme, derived.dark}} {
			pass := func(foreground, background rgb, ratio float64) {
				if got := contrast(foreground, background); got < ratio {
					t.Errorf("%s: %s on %s is %.2f", color, foreground, background, got)
				}
			}
			shades := theme.shades
			pass(shades.foreground, shades.solid, 4.5)
			pass(shades.foreground, shades.hover, 4.5)
			pass(shades.text, shades.subtle, 4.5)
			pass(over(shades.ring, shades.subtle, ringOpacity), shades.subtle, 3)
			for _, surface := range theme.theme.surfaces {
				pass(shades.text, surface, 4.5)
				pass(over(shades.ring, surface, ringOpacity), surface, 3)
				pass(shades.chart, surface, 3)
			}
		}
	}
}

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
