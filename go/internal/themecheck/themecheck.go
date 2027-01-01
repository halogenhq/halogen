// Package themecheck holds a theme to the version of the theme contract that
// it targets and to the design system's contrast rules, over a renderer's
// stylesheet. The rules are @halogenhq/core's: contrast.json and
// theme-contract.json are copies of its css/ files.
package themecheck

import (
	_ "embed"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"

	"github.com/mazznoer/csscolorparser"

	"halogenhq.dev/halogen/internal/stylesheet"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

//go:embed contrast.json
var contrastRules []byte

//go:embed theme-contract.json
var themeContracts []byte

type contract struct {
	Tokens []string `json:"tokens"`
	Hooks  []string `json:"hooks"`
}

type contrastRule struct {
	Ratio   float64            `json:"ratio"`
	Opacity *float64           `json:"opacity"`
	Modes   []schema.ThemeMode `json:"modes"`
	Pairs   [][2]string        `json:"pairs"`
}

// Problems returns every rule that theme breaks over base, the renderer's
// stylesheets.
func Problems(theme testhook.Theme, base ...*stylesheet.Sheet) []string {
	problems := slices.Clone(theme.Problems)
	var contracts map[string]contract
	if err := json.Unmarshal(themeContracts, &contracts); err != nil {
		return append(problems, err.Error())
	}
	if version, ok := contracts[strconv.Itoa(theme.Contract)]; ok {
		problems = append(problems, contractProblems(theme.Contract, version, theme.Stylesheets)...)
	}

	return append(problems, Contrast(slices.Concat(base, theme.Stylesheets), theme.Light, theme.Dark, schema.ThemeModeLight, schema.ThemeModeDark)...)
}

func contractProblems(version int, contract contract, sheets []*stylesheet.Sheet) []string {
	var problems []string
	report := func(problem string) {
		if !slices.Contains(problems, problem) {
			problems = append(problems, problem)
		}
	}
	for _, sheet := range sheets {
		for _, token := range sheet.Properties {
			if !slices.Contains(contract.Tokens, token) {
				report(fmt.Sprintf("%s sets %s, which isn't a token of version %d of the theme contract: set only its tokens", sheet.Path, token, version))
			}
		}
		for _, selected := range sheet.Selected {
			var what string
			switch selected.Kind {
			case stylesheet.Attribute:
				if slices.Contains(contract.Hooks, selected.Name) {
					continue
				}
				what = "the attribute " + selected.Name
			case stylesheet.Class:
				if selected.Name == "dark" {
					continue
				}
				what = "the class ." + selected.Name
			case stylesheet.ID:
				what = "the ID #" + selected.Name
			case stylesheet.Element:
				what = "the element " + selected.Name
			}
			report(fmt.Sprintf("%s selects %s, the renderer's own markup: style the root, .dark and the hooks of version %d of the theme contract alone", sheet.Path, what, version))
		}
	}

	return problems
}

// Contrast returns each pair of tokens that its rule refuses in one of modes,
// with sheets in the page's order and the tokens of the colors over them.
func Contrast(sheets []*stylesheet.Sheet, lightColors, darkColors []stylesheet.Declaration, modes ...schema.ThemeMode) []string {
	var contrast struct {
		Rules []contrastRule `json:"rules"`
	}
	if err := json.Unmarshal(contrastRules, &contrast); err != nil {
		return []string{err.Error()}
	}
	var broken []string
	densities := map[string][]string{}
	for _, mode := range modes {
		for _, density := range []schema.Density{schema.DensityComfortable, schema.DensityCompact} {
			tokens := tokensOf(sheets, lightColors, darkColors, mode, density)
			for _, rule := range contrast.Rules {
				if len(rule.Modes) > 0 && !slices.Contains(rule.Modes, mode) {
					continue
				}
				opacity := 1.0
				if rule.Opacity != nil {
					opacity = *rule.Opacity
				}
				for _, pair := range rule.Pairs {
					ratio, err := tokens.contrast(pair[0], pair[1], opacity)
					if err == nil && ratio >= rule.Ratio {
						continue
					}
					problem := fmt.Sprintf("--%s on --%s is %.2f:1 in %s mode, under %g:1", pair[0], pair[1], ratio, mode, rule.Ratio)
					if err != nil {
						problem = fmt.Sprintf("%s in %s mode", err, mode)
					}
					if densities[problem] == nil {
						broken = append(broken, problem)
					}
					if !slices.Contains(densities[problem], string(density)) {
						densities[problem] = append(densities[problem], string(density))
					}
				}
			}
		}
	}
	for i, problem := range broken {
		broken[i] = fmt.Sprintf("%s (%s)", problem, strings.Join(densities[problem], " and "))
	}

	return broken
}

type tokens map[string]string

// The values that the layout computes: the root's, then the density's over them.
func tokensOf(sheets []*stylesheet.Sheet, lightColors, darkColors []stylesheet.Declaration, mode schema.ThemeMode, density schema.Density) tokens {
	root := tokens{}
	set := func(into tokens, declarations []stylesheet.Declaration) {
		for _, declaration := range declarations {
			into[declaration.Name] = declaration.Value
		}
	}
	isRoot := func(selector string) bool {
		return selector == ":root" || selector == ":host" || mode == schema.ThemeModeDark && selector == ".dark"
	}
	own := tokens{}
	densitySelector := "[data-halogen-density=" + string(density) + "]"
	for _, sheet := range sheets {
		for _, rule := range sheet.Rules {
			if slices.ContainsFunc(rule.Selectors, isRoot) {
				set(root, rule.Declarations)
			}
			if slices.Contains(rule.Selectors, densitySelector) {
				set(own, rule.Declarations)
			}
		}
	}
	set(root, lightColors)
	if mode == schema.ThemeModeDark {
		set(root, darkColors)
	}
	layout := tokens{}
	for name, value := range root {
		if value, ok := root.substitute(value, 0); ok {
			layout[name] = value
		}
	}
	declared := maps.Clone(layout)
	maps.Copy(declared, own)
	for name, value := range own {
		if value, ok := declared.substitute(value, 0); ok {
			layout[name] = value
		} else {
			delete(layout, name)
		}
	}

	return layout
}

// Replaces each var() with its token or its fallback. A value that refers to itself or to a token that isn't set has none.
func (t tokens) substitute(value string, depth int) (string, bool) {
	before, after, found := strings.Cut(value, "var(")
	if !found {
		return value, true
	}
	if depth > 32 {
		return "", false
	}
	open := 1
	end := strings.IndexFunc(after, func(r rune) bool {
		switch r {
		case '(':
			open++
		case ')':
			open--
		}

		return open == 0
	})
	if end < 0 {
		return "", false
	}
	name, fallback, hasFallback := strings.Cut(after[:end], ",")
	replacement, ok := t[strings.TrimSpace(name)]
	if !ok {
		if !hasFallback {
			return "", false
		}
		replacement = strings.TrimSpace(fallback)
	}
	if replacement, ok = t.substitute(replacement, depth+1); !ok {
		return "", false
	}

	return t.substitute(before+replacement+after[end+1:], depth+1)
}

func (t tokens) color(token string) (csscolorparser.Color, error) {
	value, ok := t["--"+token]
	if !ok {
		return csscolorparser.Color{}, fmt.Errorf("--%s isn't defined", token)
	}
	color, err := csscolorparser.Parse(value)
	if err != nil {
		return csscolorparser.Color{}, fmt.Errorf("--%s is %s, which isn't a color that the check reads", token, value)
	}

	return color, nil
}

// The WCAG 2.x contrast of foreground at opacity over background, which lies over the page's where it isn't opaque.
func (t tokens) contrast(foreground, background string, opacity float64) (float64, error) {
	below, err := t.color(background)
	if err != nil {
		return 0, err
	}
	if below.A < 1 {
		page, err := t.color("background")
		if err != nil {
			return 0, err
		}
		below = over(below, below.A, page)
	}
	top, err := t.color(foreground)
	if err != nil {
		return 0, err
	}
	drawn, surface := luminance(over(top, top.A*opacity, below)), luminance(below)

	return (max(drawn, surface) + 0.05) / (min(drawn, surface) + 0.05), nil
}

func over(color csscolorparser.Color, alpha float64, below csscolorparser.Color) csscolorparser.Color {
	mix := func(color, below float64) float64 { return color*alpha + below*(1-alpha) }

	return csscolorparser.Color{R: mix(color.R, below.R), G: mix(color.G, below.G), B: mix(color.B, below.B), A: 1}
}

func luminance(color csscolorparser.Color) float64 {
	linear := color.LinearRgb()

	return 0.2126*linear[0] + 0.7152*linear[1] + 0.0722*linear[2]
}
