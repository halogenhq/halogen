package themecheck

import (
	"os"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/stylesheet"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

const core = "../../../packages/core/css/"

func read(t *testing.T, name string) string {
	t.Helper()
	content, err := os.ReadFile(core + name)
	if err != nil {
		t.Fatal(err)
	}

	return string(content)
}

// A renderer's stylesheet starts from core's preset and tokens.
func base(t *testing.T) []*stylesheet.Sheet {
	t.Helper()

	return []*stylesheet.Sheet{stylesheet.Parse("preset.css", read(t, "preset.css")), stylesheet.Parse("tokens.css", read(t, "tokens.css"))}
}

func theme(css string) testhook.Theme {
	return testhook.Theme{ID: "soft-theme", Contract: 2, Stylesheets: []*stylesheet.Sheet{stylesheet.Parse("theme.css", css)}}
}

func TestTheContrastRulesAndTheThemeContractAreCores(t *testing.T) {
	for name, copied := range map[string][]byte{"contrast.json": contrastRules, "theme-contract.json": themeContracts} {
		if read(t, name) != string(copied) {
			t.Errorf("copy packages/core/css/%s to go/internal/themecheck/%s", name, name)
		}
	}
}

func TestHalogensOwnTokensKeepTheContrastRules(t *testing.T) {
	if problems := contrastProblems(base(t), testhook.Theme{}); len(problems) > 0 {
		t.Errorf("the default tokens break\n%s", strings.Join(problems, "\n"))
	}
}

const soft = `
	:root { --radius: 0.75rem; --primary: #6d28d9; --primary-foreground: #ffffff; --primary-hover: #5b21b6; --primary-subtle: #f3effe;
		--primary-text: #6d28d9; --ring: #2e1065; --chart-1: #7c3aed; }
	.dark { --primary: #7c3aed; --primary-foreground: #ffffff; --primary-hover: #6d28d9; --primary-subtle: #1a1230;
		--primary-text: #c4b5fd; --ring: #ddd6fe; --chart-1: #a78bfa; }
	[data-halogen-density='compact'] { --row-h: 2.25rem; --nav-item-h: 1.625rem; }
	[data-halogen-layout] { letter-spacing: 0.005em; }`

func TestAConformingThemeChangesTheTokensInBothModes(t *testing.T) {
	soft := theme(soft)
	if problems := Problems(soft, base(t)...); len(problems) > 0 {
		t.Errorf("the theme breaks\n%s", strings.Join(problems, "\n"))
	}
	sheets := slices.Concat(base(t), soft.Stylesheets)
	expect := func(computed tokens, want map[string]string) {
		t.Helper()
		for token, value := range want {
			if computed[token] != value {
				t.Errorf("%s is %s, not %s", token, computed[token], value)
			}
		}
	}
	// --sidebar-primary refers to the theme's primary.
	expect(tokensOf(sheets, soft, light, schema.DensityComfortable), map[string]string{
		"--primary": "#6d28d9", "--sidebar-primary": "#6d28d9", "--radius": "0.75rem", "--row-h": "3rem",
	})
	// The theme leaves --background as it is.
	expect(tokensOf(sheets, soft, dark, schema.DensityCompact), map[string]string{
		"--primary": "#7c3aed", "--background": "#10110f", "--row-h": "2.25rem",
	})
	// The theme's colors apply over its stylesheet.
	soft.Light = []stylesheet.Declaration{{Name: "--primary", Value: "#3654d5"}}
	expect(tokensOf(sheets, soft, light, schema.DensityComfortable), map[string]string{"--primary": "#3654d5"})
}

func TestAThemeThatFadesItsTextOrSetsAnUnknownTokenDoesNotConform(t *testing.T) {
	problems := Problems(theme(":root { --muted-foreground: #a3a6ad; --glow: 0 0 1rem #6d28d9; }"), base(t)...)
	for _, want := range []string{
		"theme.css sets --glow, which isn't a token of version 2 of the theme contract: set only its tokens",
		"--muted-foreground on --background is 2.33:1 in light mode, under 4.5:1 (comfortable and compact)",
	} {
		if !slices.Contains(problems, want) {
			t.Errorf("the problems have no %q:\n%s", want, strings.Join(problems, "\n"))
		}
	}
	if slices.ContainsFunc(problems, func(problem string) bool { return strings.Contains(problem, "dark mode") }) {
		t.Errorf("a light token breaks dark mode:\n%s", strings.Join(problems, "\n"))
	}
}

func TestAThemeThatStylesTheRenderersMarkupDoesNotConform(t *testing.T) {
	problems := Problems(theme(`[data-halogen-card][data-halogen-state='open']:hover, .dark { --radius: 0; }
		[data-halogen-card] h2, [data-slot='card'], .card, #main, h2 { margin: 0; }`), base(t)...)
	var want []string
	for _, what := range []string{"the element h2", "the attribute data-slot", "the class .card", "the ID #main"} {
		want = append(want, "theme.css selects "+what+", the renderer's own markup: style the root, .dark and the hooks of version 2 of the theme contract alone")
	}
	if !slices.Equal(problems, want) {
		t.Errorf("the problems are\n%s\nnot\n%s", strings.Join(problems, "\n"), strings.Join(want, "\n"))
	}
}

func TestAVarResolvesToItsTokenOrItsFallback(t *testing.T) {
	tokens := tokens{"--a": "#ffffff", "--b": "var(--a)", "--c": "var(--missing, var(--b))", "--d": "var(--e)", "--e": "var(--d)"}
	for value, want := range map[string]string{"var(--c)": "#ffffff", "0 0 1px var(--b)": "0 0 1px #ffffff", "var(--d)": "", "var(--missing)": "", "var(--a": ""} {
		if got, ok := tokens.substitute(value, 0); got != want || ok != (want != "") {
			t.Errorf("%s is %q, %t", value, got, ok)
		}
	}
}
