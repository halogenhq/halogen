package stylesheet

import (
	"reflect"
	"slices"
	"strings"
	"testing"
	"testing/fstest"
)

func TestAStylesheetIsReadForItsTokenRulesAndTheURLsItLoads(t *testing.T) {
	sheet := Parse("theme.css", `@import url("base.css");
		@layer theme { :root { --font-sans: Inter; } }
		@font-face { font-family: Soft; src: url(fonts/soft.woff2) format("woff2"); }
		:root, :host { --radius: 0.75rem; --primary: #6d28d9 !important; }
		[data-halogen-density="compact"] { --row-h: 2.25rem; }
		[data-halogen-sidebar] { background: url('images/grain.svg'); --sidebar: #fbfaff; }
		@media (pointer: coarse) { :root { --row-h: 3rem; } }`)
	if want := []Rule{
		{[]string{":root", ":host"}, []Declaration{{"--radius", "0.75rem"}, {"--primary", "#6d28d9"}}},
		{[]string{"[data-halogen-density=compact]"}, []Declaration{{"--row-h", "2.25rem"}}},
		{[]string{"[data-halogen-sidebar]"}, []Declaration{{"--sidebar", "#fbfaff"}}},
	}; !reflect.DeepEqual(sheet.Rules, want) {
		t.Errorf("the rules are %v, not %v", sheet.Rules, want)
	}
	if want := []string{"--font-sans", "--radius", "--primary", "--row-h", "--sidebar", "--row-h"}; !slices.Equal(sheet.Properties, want) {
		t.Errorf("the properties are %v, not %v", sheet.Properties, want)
	}
	if want := []Load{{"style-src", "base.css"}, {"font-src", "fonts/soft.woff2"}, {"img-src", "images/grain.svg"}}; !slices.Equal(sheet.Loads, want) {
		t.Errorf("the stylesheet loads %v, not %v", sheet.Loads, want)
	}
}

func TestARuleNamesTheAttributesClassesIDsAndElementsThatItSelects(t *testing.T) {
	sheet := Parse("theme.css", `[data-halogen-card]:is(.dark, :not(#main)) > h2::before { color: inherit; }
		[data-halogen-sidebar]:nth-child(2n + 1):hover { & .brand { margin: 0; } [data-icon]:hover { margin: 0; } }
		@media (width >= 40rem) { [data-slot='card'] * { margin: 0; } }
		@keyframes pulse { from { opacity: 0; } to { opacity: 1; } }`)
	if want := []Selected{
		{Attribute, "data-halogen-card"},
		{Class, "dark"},
		{ID, "main"},
		{Element, "h2"},
		{Attribute, "data-halogen-sidebar"},
		{Class, "brand"},
		{Attribute, "data-icon"},
		{Attribute, "data-slot"},
	}; !slices.Equal(sheet.Selected, want) {
		t.Errorf("the rules select %v, not %v", sheet.Selected, want)
	}
}

func TestAStylesheetSkipsWhatDoesntParse(t *testing.T) {
	sheet := Parse("theme.css", `/* :root { --comment: 1; } */ } :root { color; --radius: 1rem; : red; --map: { a: b; }; --note: "}"; `+
		`--url: url( 'a\20 b.svg' ) } .sm\:card { --x: image-set(src("c.png") 1x) `)
	if want := []Rule{
		{[]string{":root"}, []Declaration{{"--radius", "1rem"}, {"--map", "{ a: b; }"}, {"--note", `"}"`}, {"--url", `url( 'a\20 b.svg' )`}}},
		{[]string{`.sm\:card`}, []Declaration{{"--x", `image-set(src("c.png") 1x)`}}},
	}; !reflect.DeepEqual(sheet.Rules, want) {
		t.Errorf("the rules are %v, not %v", sheet.Rules, want)
	}
	if want := []Load{{"img-src", "a b.svg"}, {"img-src", "c.png"}}; !slices.Equal(sheet.Loads, want) {
		t.Errorf("the stylesheet loads %v, not %v", sheet.Loads, want)
	}
	if want := []Selected{{Class, "sm:card"}}; !slices.Equal(sheet.Selected, want) {
		t.Errorf("the rules select %v, not %v", sheet.Selected, want)
	}
}

func TestAURLIsAFileOfTheThemeThePublicDirectoryOrAnotherOrigin(t *testing.T) {
	for url, want := range map[string]location{
		"fonts/soft.woff2":                     relative,
		"../soft.woff2":                        relative,
		"fonts/soft.woff2?v=1:2":               relative,
		"/fonts/soft.woff2":                    public,
		"https://fonts.example.com/soft.woff2": origin,
		"//fonts.example.com/soft.woff2":       origin,
		"DATA:font/woff2;base64,AAAA":          inline,
		"#shadow":                              nowhere,
		"":                                     nowhere,
	} {
		if got := locate(url); got != want {
			t.Errorf("%q is at %d, not %d", url, got, want)
		}
	}
}

func TestARelativeURLResolvesInsideTheThemesFiles(t *testing.T) {
	for _, file := range []struct{ from, url, want string }{
		{"theme.css", "./fonts/serif.woff2?v=1", "fonts/serif.woff2"},
		{"css/print.css", "../shared/./tokens.css", "shared/tokens.css"},
	} {
		if got, ok := resolve(file.from, file.url); !ok || got != file.want {
			t.Errorf("%s in %s is %q, %t", file.url, file.from, got, ok)
		}
	}
	if file, ok := resolve("theme.css", "../outside.css"); ok {
		t.Errorf("a file outside the theme resolves to %s", file)
	}
}

func nothing(string, string) bool { return false }

func TestAThemeLoadsItsOwnFilesAfterThoseItImports(t *testing.T) {
	sheets, problems := Read(fstest.MapFS{
		"theme.css":        {Data: []byte("@import 'density.css'; @font-face { src: url(fonts/soft.woff2); } [data-halogen-layout] { background: url(data:image/svg+xml;base64,PHN2Zy8+); }")},
		"density.css":      {Data: []byte("@import url(theme.css);")},
		"fonts/soft.woff2": {},
	}, "theme.css", nothing)
	var paths []string
	for _, sheet := range sheets {
		paths = append(paths, sheet.Path)
	}
	if !slices.Equal(paths, []string{"density.css", "theme.css"}) || len(problems) > 0 {
		t.Errorf("the theme loads %v with the problems %v", paths, problems)
	}
}

func TestAThemeNamesEachFileThatAPanelCantServe(t *testing.T) {
	files := fstest.MapFS{"latin1.css": {Data: []byte{0xe9}}, "theme.css": {Data: []byte(`@import url(../outside.css);
		@import "latin1.css";
		@font-face { src: url('https://fonts.example.com/broken.woff2') format('woff2'); }
		@font-face { src: url(data:font/woff2;base64,d09GMgABAAAAAA) format('woff2'); }
		@font-face { src: url(/fonts/broken.woff2) format('woff2'); }
		@font-face { src: url(fonts/missing.woff2) format('woff2'); }`)}}
	_, problems := Read(files, "theme.css", nothing)
	want := []string{
		"theme.css loads ../outside.css, which is outside the theme's files",
		"latin1.css isn't UTF-8",
		"theme.css loads https://fonts.example.com/broken.woff2 from an origin that the panel's Content Security Policy doesn't allow for font-src",
		"theme.css inlines a data: URL that the panel's Content Security Policy doesn't allow for font-src",
		"theme.css loads /fonts/broken.woff2 from the application's public directory",
		"theme.css loads fonts/missing.woff2, but the theme's files have no fonts/missing.woff2",
	}
	if !slices.EqualFunc(problems, want, strings.HasPrefix) {
		t.Errorf("the problems are\n%s\nnot\n%s", strings.Join(problems, "\n"), strings.Join(want, "\n"))
	}

	_, allowed := Read(files, "theme.css", func(directive, url string) bool {
		return directive == "font-src" && (strings.HasPrefix(url, "https://fonts.example.com/") || strings.HasPrefix(url, "data:"))
	})
	if len(allowed) != len(want)-2 {
		t.Errorf("a panel that allows the origin and data: refuses\n%s", strings.Join(allowed, "\n"))
	}
}
