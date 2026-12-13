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

// The default cobalt and The Forge's blue, as the Rust edition's palette
// derives them: solid, foreground, hover, subtle, text, ring and chart, in
// light and dark mode.
var editionShades = []struct {
	brand       string
	light, dark [7]string
}{
	{
		"#3654d5",
		[7]string{"#3654d5", "#ffffff", "#2a44c4", "#ecf2ff", "#3552d3", "#141a94", "#3e5ed8"},
		[7]string{"#4c6cd9", "#ffffff", "#3f5dc8", "#1c253f", "#99b5ff", "#9bb6ff", "#668af9"},
	},
	{
		"#1447e6",
		[7]string{"#1447e6", "#ffffff", "#0834d4", "#ebf2ff", "#2655d3", "#032096", "#3261d8"},
		[7]string{"#3164e7", "#ffffff", "#2353d6", "#1a263f", "#94b6ff", "#96b8ff", "#5d8cf9"},
	},
}

func TestBothEditionsDeriveTheSameShades(t *testing.T) {
	for _, want := range editionShades {
		brand, ok := parseBrandColor(want.brand)
		if !ok {
			t.Fatalf("%s isn't a brand color", want.brand)
		}
		derived := derivePalette(brand)
		for _, mode := range []struct {
			name     string
			shades   shades
			expected [7]string
		}{{"light", derived.light, want.light}, {"dark", derived.dark, want.dark}} {
			s := mode.shades
			for i, got := range []rgb{s.solid, s.foreground, s.hover, s.subtle, s.text, s.ring, s.chart} {
				if got.String() != mode.expected[i] {
					t.Errorf("%s in %s mode: shade %d is %s, not %s", want.brand, mode.name, i, got, mode.expected[i])
				}
			}
		}
	}
}

func TestADarkSolidIsSofterThanTheLightOne(t *testing.T) {
	chroma := func(c rgb) float64 {
		color, _ := parseBrandColor(c.String())
		return color.chroma
	}
	for _, color := range []string{"#3654d5", "#1447e6", "#16a34a", "#dc2626", "#9333ea"} {
		brand, _ := parseBrandColor(color)
		derived := derivePalette(brand)
		if chroma(derived.dark.solid) >= chroma(derived.light.solid) || chroma(derived.dark.hover) >= chroma(derived.light.hover) {
			t.Errorf("%s: the dark solid %s or hover %s is no softer than %s or %s", color, derived.dark.solid, derived.dark.hover, derived.light.solid, derived.light.hover)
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
