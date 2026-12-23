// Package palette derives the shades of a color that a panel's tokens need
// from one brand color (DS-02): each slot keeps the brand's hue and its
// chroma up to the slot's limit, softer for the dark theme's solid, starts at the lightness of the default theme's own slot and moves
// away from what it sits on until it reaches WCAG 2.x contrast against the
// theme's surfaces. csscolorparser reads the brand color and converts it to
// and from Oklch; this package holds only Halogen's policy, as the Rust
// implementation's palette does.
package palette

import (
	"fmt"
	"math"

	"github.com/mazznoer/csscolorparser"
)

type rgb [3]uint8

// String returns the color in hex, such as #1447e6.
func (c rgb) String() string {
	return fmt.Sprintf("#%02x%02x%02x", c[0], c[1], c[2])
}

// The two texts on a solid: white, and the near-black of the default theme.
var (
	white    = rgb{255, 255, 255}
	darkText = rgb{0x17, 0x17, 0x17}
)

// The hue is in radians.
type oklch struct {
	l, chroma, hue float64
}

func parseBrandColor(color string) (oklch, bool) {
	parsed, err := csscolorparser.Parse(color)
	if err != nil || parsed.A < 1 {
		return oklch{}, false
	}
	values := parsed.Oklch()

	return oklch{values[0], values[1], values[2]}, true
}

// Chroma is lowered until the color fits sRGB, which keeps its lightness and hue.
func toRGB(color oklch) rgb {
	srgb := func(chroma float64) csscolorparser.Color {
		return csscolorparser.FromOklch(color.l, chroma, color.hue, 1)
	}
	inBounds := func(c csscolorparser.Color) bool {
		return c.R >= 0 && c.R <= 1 && c.G >= 0 && c.G <= 1 && c.B >= 0 && c.B <= 1
	}
	chroma := color.chroma
	if !inBounds(srgb(chroma)) {
		inside, outside := 0.0, chroma
		for range 24 {
			middle := (inside + outside) / 2
			if inBounds(srgb(middle)) {
				inside = middle
			} else {
				outside = middle
			}
		}
		chroma = inside
	}
	r, g, b, _ := srgb(chroma).Clamp().RGBA255()

	return rgb{r, g, b}
}

// As WCAG 2.x defines it.
func luminance(c rgb) float64 {
	linear := func(channel uint8) float64 {
		value := float64(channel) / 255
		if value <= 0.04045 {
			return value / 12.92
		}
		return math.Pow((value+0.055)/1.055, 2.4)
	}

	return 0.2126*linear(c[0]) + 0.7152*linear(c[1]) + 0.0722*linear(c[2])
}

func contrast(a, b rgb) float64 {
	la, lb := luminance(a), luminance(b)

	return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
}

// As @halogenhq/core's css/tokens.css has them.
type paletteTheme struct {
	// The background, muted, card and sidebar surfaces.
	surfaces [4]rgb
	// Text, rings and chart marks get lighter to stand out on dark surfaces.
	isDark bool
	solid  func(l float64) float64
	// Dark surfaces soften the brand's chroma, so that a large fill doesn't glare.
	solidChroma float64
	// The opacity of the tint that the color draws under its own text.
	tint  float64
	text  [2]float64
	ring  [2]float64
	chart [2]float64
}

var lightTheme = paletteTheme{
	surfaces:    [4]rgb{white, {0xf5, 0xf5, 0xf5}, white, {0xfa, 0xfa, 0xfa}},
	solid:       func(l float64) float64 { return min(max(l, 0.45), 0.8) },
	solidChroma: 1,
	tint:        0.1,
	text:        [2]float64{0.5, 0.2},
	ring:        [2]float64{0.55, 0.19},
	chart:       [2]float64{0.53, 0.19},
}

var darkTheme = paletteTheme{
	surfaces:    [4]rgb{{0x0a, 0x0a, 0x0a}, {0x26, 0x26, 0x26}, {0x17, 0x17, 0x17}, {0x17, 0x17, 0x17}},
	isDark:      true,
	solid:       func(l float64) float64 { return min(max(l+0.06, 0.5), 0.85) },
	solidChroma: 0.85,
	tint:        0.2,
	text:        [2]float64{0.78, 0.14},
	ring:        [2]float64{0.7, 0.15},
	chart:       [2]float64{0.66, 0.17},
}

type shades struct {
	solid, foreground, text, onText, ring, chart rgb
}

// Palette is a color's shades in the light and the dark theme.
type Palette struct {
	light, dark shades
}

func derivePalette(brand oklch) Palette {
	return Palette{light: deriveShades(brand, lightTheme), dark: deriveShades(brand, darkTheme)}
}

func deriveShades(brand oklch, theme paletteTheme) shades {
	at := func(l, chroma float64) oklch { return oklch{l, chroma, brand.hue} }
	solidChroma := brand.chroma * theme.solidChroma
	start := at(theme.solid(brand.l), solidChroma)
	foreground := textOn(toRGB(start))
	// A solid under white text darkens until the text reads, and one under
	// dark text lightens.
	_, solid := fit(start, foreground != white, []rgb{foreground}, 4.5, 0)
	behindText := theme.surfaces[:]
	for _, surface := range theme.surfaces {
		behindText = append(behindText, over(solid, surface, theme.tint))
	}
	shade := func(slot [2]float64) oklch { return at(slot[0], min(brand.chroma, slot[1])) }
	_, text := fit(shade(theme.text), theme.isDark, behindText, 4.5, theme.tint)
	_, ring := fit(shade(theme.ring), theme.isDark, theme.surfaces[:], 3, 0)
	_, chart := fit(shade(theme.chart), theme.isDark, theme.surfaces[:], 3, 0)

	return shades{solid: solid, foreground: foreground, text: text, onText: textOn(text), ring: ring, chart: chart}
}

func textOn(solid rgb) rgb {
	if contrast(white, solid) >= contrast(darkText, solid) {
		return white
	}

	return darkText
}

// Blended in sRGB, as the browser composites it.
func over(color, background rgb, opacity float64) rgb {
	var mixed rgb
	for i := range mixed {
		mixed[i] = uint8(math.Round(float64(color[i])*opacity + float64(background[i])*(1-opacity)))
	}

	return mixed
}

// fit moves color until it holds ratio on each of backgrounds, and on its own
// tint over them.
func fit(color oklch, lighter bool, backgrounds []rgb, ratio, tint float64) (float64, rgb) {
	color.l = min(max(color.l, 0), 1)
	for {
		shown := toRGB(color)
		atEnd := color.l <= 0
		if lighter {
			atEnd = color.l >= 1
		}
		passes := true
		for _, background := range backgrounds {
			if contrast(shown, background) < ratio || contrast(shown, over(shown, background, tint)) < ratio {
				passes = false
				break
			}
		}
		if atEnd || passes {
			return color.l, shown
		}
		step := -0.005
		if lighter {
			step = 0.005
		}
		color.l = min(max(color.l+step, 0), 1)
	}
}

// Of returns the palette that color derives, such as #1447e6, royalblue,
// rgb(20 71 230) or oklch(0.505 0.2 268), or false when it isn't an opaque
// CSS color.
func Of(color string) (Palette, bool) {
	brand, ok := parseBrandColor(color)
	if !ok {
		return Palette{}, false
	}

	return derivePalette(brand), true
}

// Declarations returns the tokens of the color named name in light or dark
// mode, as CSS declarations: the primary color's fill, text, focus ring and
// chart mark, a registered color's fill and text, and the one shade that
// reads as text for the others, whose tokens the components draw text in.
func (p Palette) Declarations(name string, dark bool) []string {
	shades := p.light
	if dark {
		shades = p.dark
	}
	switch name {
	case "gray":
		return []string{"--gray:" + shades.text.String()}
	case "danger":
		return []string{"--destructive:" + shades.text.String()}
	case "success", "warning", "info":
		return []string{"--" + name + ":" + shades.text.String(), "--" + name + "-foreground:" + shades.onText.String()}
	}
	tokens := []string{
		"--" + name + ":" + shades.solid.String(),
		"--" + name + "-foreground:" + shades.foreground.String(),
		"--" + name + "-text:" + shades.text.String(),
	}
	if name == "primary" {
		tokens = append(tokens, "--ring:"+shades.ring.String(), "--chart-1:"+shades.chart.String())
	}

	return tokens
}
