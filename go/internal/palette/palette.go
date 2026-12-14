// Package palette derives the shades of a color that a panel's tokens need
// from one brand color (DS-02): each slot keeps the brand's hue and its
// chroma up to the slot's limit, softer for the dark theme's solid and
// hover, starts at the lightness of the default theme's own slot and moves
// away from what it sits on until it reaches WCAG 2.x contrast against the
// theme's surfaces. csscolorparser reads the brand color and converts it to
// and from Oklch; this package holds only Halogen's policy, as the Rust
// edition's palette does.
package palette

import (
	"fmt"
	"math"

	"github.com/mazznoer/csscolorparser"
)

// rgb is an sRGB color of 8-bit channels, as the stylesheet gets it.
type rgb [3]uint8

// String returns the color in hex, such as #1447e6.
func (c rgb) String() string {
	return fmt.Sprintf("#%02x%02x%02x", c[0], c[1], c[2])
}

var white = rgb{255, 255, 255}

// ringOpacity is the opacity at which the renderer's controls draw their
// focus ring, which holds its contrast at it.
const ringOpacity = 0.5

// oklch is a color in Oklch, its hue in radians.
type oklch struct {
	l, chroma, hue float64
}

// parseBrandColor returns the color that color names in CSS, such as
// #1447e6, royalblue, rgb(20 71 230) or oklch(0.505 0.2 268), or false when
// it isn't a CSS color or isn't opaque.
func parseBrandColor(color string) (oklch, bool) {
	parsed, err := csscolorparser.Parse(color)
	if err != nil || parsed.A < 1 {
		return oklch{}, false
	}
	values := parsed.Oklch()

	return oklch{values[0], values[1], values[2]}, true
}

// toRGB returns the nearest sRGB color: chroma is lowered until the color
// fits sRGB, keeping lightness and hue.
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

// luminance returns a color's relative luminance, as WCAG 2.x defines it.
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

// contrast returns the WCAG 2.x contrast ratio between two colors.
func contrast(a, b rgb) float64 {
	la, lb := luminance(a), luminance(b)

	return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
}

// paletteTheme is the default theme's surfaces in light or dark mode
// (@halogenhq/core's css/tokens.css), and where its slots start.
type paletteTheme struct {
	// surfaces are the background, inset, card and popover surfaces.
	surfaces [4]rgb
	// darkText is the near-black text that a light solid takes instead of
	// white.
	darkText rgb
	// isDark is whether text, rings and chart marks get lighter to stand
	// out, as they do on dark surfaces.
	isDark bool
	solid  func(l float64) float64
	// solidChroma is the share of the brand's chroma that the solid and its
	// hover keep: dark surfaces soften it, so that a large fill doesn't
	// glare.
	solidChroma float64
	subtle      [3]float64
	text        [2]float64
	ring        [2]float64
	chart       [2]float64
}

var lightTheme = paletteTheme{
	surfaces:    [4]rgb{{0xf8, 0xf9, 0xfb}, {0xf2, 0xf4, 0xf6}, white, white},
	darkText:    rgb{0x12, 0x14, 0x18},
	solid:       func(l float64) float64 { return min(max(l, 0.45), 0.8) },
	solidChroma: 1,
	subtle:      [3]float64{0.96, 0.2, 0.04},
	text:        [2]float64{0.5, 0.2},
	ring:        [2]float64{0.55, 0.19},
	chart:       [2]float64{0.53, 0.19},
}

var darkTheme = paletteTheme{
	surfaces:    [4]rgb{{0x0d, 0x0e, 0x11}, {0x12, 0x14, 0x17}, {0x19, 0x1a, 0x1d}, {0x1f, 0x20, 0x23}},
	darkText:    rgb{0x0d, 0x0e, 0x11},
	isDark:      true,
	solid:       func(l float64) float64 { return min(max(l+0.06, 0.5), 0.85) },
	solidChroma: 0.85,
	subtle:      [3]float64{0.27, 0.25, 0.05},
	text:        [2]float64{0.78, 0.14},
	ring:        [2]float64{0.7, 0.15},
	chart:       [2]float64{0.66, 0.17},
}

// shades is a color's slots in one theme: its solid, the text on it, its
// hover, its subtle background and its text on a surface or the subtle,
// with the focus ring and the chart mark that the primary color gives too.
type shades struct {
	solid, foreground, hover, subtle, text, ring, chart rgb
}

// Palette is a color's shades in the light and the dark theme.
type Palette struct {
	light, dark shades
}

// derivePalette returns brand's shades in both themes.
func derivePalette(brand oklch) Palette {
	return Palette{light: deriveShades(brand, lightTheme), dark: deriveShades(brand, darkTheme)}
}

func deriveShades(brand oklch, theme paletteTheme) shades {
	at := func(l, chroma float64) oklch { return oklch{l, chroma, brand.hue} }
	solidChroma := brand.chroma * theme.solidChroma
	start := at(theme.solid(brand.l), solidChroma)
	first := toRGB(start)
	foreground := theme.darkText
	if contrast(white, first) >= contrast(theme.darkText, first) {
		foreground = white
	}
	// A solid under white text darkens until the text reads, and one under
	// dark text lightens.
	away := foreground != white
	solidL, solid := fit(start, away, []rgb{foreground}, 4.5, 1)
	hoverL := solidL - 0.05
	if away {
		hoverL = solidL + 0.05
	}
	_, hover := fit(at(hoverL, solidChroma), away, []rgb{foreground}, 4.5, 1)
	subtle := toRGB(at(theme.subtle[0], min(brand.chroma*theme.subtle[1], theme.subtle[2])))
	behindText := append(theme.surfaces[:], subtle)
	shade := func(slot [2]float64) oklch { return at(slot[0], min(brand.chroma, slot[1])) }
	_, text := fit(shade(theme.text), theme.isDark, behindText, 4.5, 1)
	_, ring := fit(shade(theme.ring), theme.isDark, behindText, 3, ringOpacity)
	_, chart := fit(shade(theme.chart), theme.isDark, theme.surfaces[:], 3, 1)

	return shades{solid: solid, foreground: foreground, hover: hover, subtle: subtle, text: text, ring: ring, chart: chart}
}

// over returns color drawn at opacity over background, blended in sRGB as
// the browser composites it.
func over(color, background rgb, opacity float64) rgb {
	var mixed rgb
	for i := range mixed {
		mixed[i] = uint8(math.Round(float64(color[i])*opacity + float64(background[i])*(1-opacity)))
	}

	return mixed
}

// fit returns color, moved lighter or darker in steps of 0.005 lightness
// until, drawn at opacity, it has ratio against each of backgrounds, with
// the lightness it ends at.
func fit(color oklch, lighter bool, backgrounds []rgb, ratio, opacity float64) (float64, rgb) {
	color.l = min(max(color.l, 0), 1)
	for {
		shown := toRGB(color)
		atEnd := color.l <= 0
		if lighter {
			atEnd = color.l >= 1
		}
		passes := true
		for _, background := range backgrounds {
			if contrast(over(shown, background, opacity), background) < ratio {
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
// mode, as CSS declarations, with the focus ring and the chart mark for the
// primary color.
func (p Palette) Declarations(name string, dark bool) []string {
	shades := p.light
	if dark {
		shades = p.dark
	}
	tokens := []string{
		"--" + name + ":" + shades.solid.String(),
		"--" + name + "-foreground:" + shades.foreground.String(),
		"--" + name + "-hover:" + shades.hover.String(),
		"--" + name + "-subtle:" + shades.subtle.String(),
		"--" + name + "-text:" + shades.text.String(),
	}
	if name == "primary" {
		tokens = append(tokens, "--ring:"+shades.ring.String(), "--chart-1:"+shades.chart.String())
	}

	return tokens
}
