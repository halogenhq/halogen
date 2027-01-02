package halogen

import (
	"cmp"
	"context"
	"encoding/base64"
	"fmt"
	"html"
	"html/template"
	"net/http"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/vite"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/assets"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/palette"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

type panelLook struct {
	environment     func(environment config.Environment) *EnvironmentIndicator
	favicon         string
	touchIcon       string
	manifest        bool
	themeColor      *ThemeColor
	defaultMode     schema.ThemeMode
	withoutSwitcher bool
	fonts           [3]*Font
	colors          *Colors
	theme           string
	sidebar         *Sidebar
	userAvatar      func(user auth.Authenticatable) *string
	withoutUserMenu bool
	modules         []*AssetModule
	iconSets        []*IconSet
}

// Favicon sets the icon of the panel's pages in the browser's tab, at url,
// such as /favicon.svg, in place of the brand name's initials.
func (p *Panel[U]) Favicon(url string) *Panel[U] {
	p.engine.checks.sets("Favicon")
	p.engine.look.favicon = url

	return p
}

// TouchIcon sets the icon that a phone shows for the panel on its home
// screen, at url, such as /apple-touch-icon.png, a 180 px square PNG.
func (p *Panel[U]) TouchIcon(url string) *Panel[U] {
	p.engine.checks.sets("TouchIcon")
	p.engine.look.touchIcon = url

	return p
}

// Manifest serves a web app manifest at <panel>/manifest.webmanifest, of the
// brand name, the panel's path, the TouchIcon and the ThemeColor, so that the
// panel installs as an app of its own.
func (p *Panel[U]) Manifest() *Panel[U] {
	p.engine.checks.sets("Manifest")
	p.engine.look.manifest = true

	return p
}

// ThemeColor sets the color of the browser's chrome around the panel, such
// as a phone's status bar, in light and dark mode:
// halogen.NewThemeColor("#fafaf9").Dark("#10110f"), the page's own.
func (p *Panel[U]) ThemeColor(color *ThemeColor) *Panel[U] {
	p.engine.checks.sets("ThemeColor")
	p.engine.look.themeColor = color
	if color != nil {
		for _, problem := range color.problems {
			p.engine.checks.problem(problem)
		}
	}

	return p
}

// DefaultThemeMode sets the theme of a user who hasn't chosen one in the
// user menu: schema.ThemeModeSystem, which follows the system's color
// scheme, unless set.
func (p *Panel[U]) DefaultThemeMode(mode schema.ThemeMode) *Panel[U] {
	p.engine.checks.sets("DefaultThemeMode")
	p.engine.look.defaultMode = mode

	return p
}

// WithoutThemeSwitcher leaves the theme choice out of the user menu, so that
// every page has the DefaultThemeMode, whatever a user chose before.
func (p *Panel[U]) WithoutThemeSwitcher() *Panel[U] {
	p.engine.checks.sets("WithoutThemeSwitcher")
	p.engine.look.withoutSwitcher = true

	return p
}

// Font sets the panel's text in font instead of Inter:
// halogen.NewFont("Lexend").URL("/fonts/lexend.css").
func (p *Panel[U]) Font(font *Font) *Panel[U] {
	p.engine.checks.sets("Font")
	p.engine.setFont(0, font)

	return p
}

// MonoFont sets code, slugs and other monospaced text in font instead of
// JetBrains Mono.
func (p *Panel[U]) MonoFont(font *Font) *Panel[U] {
	p.engine.checks.sets("MonoFont")
	p.engine.setFont(1, font)

	return p
}

// SerifFont sets the theme's serif font, the system's serif unless set.
func (p *Panel[U]) SerifFont(font *Font) *Panel[U] {
	p.engine.checks.sets("SerifFont")
	p.engine.setFont(2, font)

	return p
}

func (p *panel) setFont(kind int, font *Font) {
	p.look.fonts[kind] = font
	if font != nil && font.problem != nil {
		p.checks.problem(font.problem)
	}
}

// Colors replaces the default theme's colors with those that colors derives
// from brand colors.
func (p *Panel[U]) Colors(colors *Colors) *Panel[U] {
	p.engine.checks.sets("Colors")
	p.engine.look.colors = colors
	if colors != nil {
		for _, problem := range colors.problems {
			p.engine.checks.problem(problem)
		}
	}

	return p
}

// Theme loads the host's theme at url, a path of the public directory such
// as /build/halogen/theme.css, in place of the renderer's stylesheet: the
// stylesheet that compiles the renderer's with the host's own utilities.
// The page loads it at its content hash, which joins the panel's Inertia
// version. The panel serves it at its own URL, compressed once for every
// request, and the browser keeps it for good. The panel fails to boot when
// the public directory has no file there.
func (p *Panel[U]) Theme(url string) *Panel[U] {
	p.engine.checks.sets("Theme")
	if !strings.HasPrefix(url, "/") || strings.HasPrefix(url, "//") || strings.ContainsAny(url, "?#") {
		p.engine.checks.problem(fmt.Errorf("the theme %q isn't a path of the public directory, such as /build/halogen/theme.css, whose file the panel hashes: compile it there", url))
	}
	p.engine.look.theme = url

	return p
}

// UserAvatarFunc sets the URL of a user's avatar in the user menu, such as
// one that their stored portrait's path gives, or nil for their initials.
// Without it, the panel shows their avatar_url attribute.
func (p *Panel[U]) UserAvatarFunc(avatar func(user *U) *string) *Panel[U] {
	p.engine.checks.sets("UserAvatarFunc")
	p.engine.look.userAvatar = nil
	if avatar != nil {
		p.engine.look.userAvatar = func(user auth.Authenticatable) *string { return avatar(users.As[U](user)) }
	}

	return p
}

// WithoutUserMenu leaves out the user menu, its items, theme choice and
// logout with it.
func (p *Panel[U]) WithoutUserMenu() *Panel[U] {
	p.engine.look.withoutUserMenu = true

	return p
}

// ThemeColor is the color of the browser's chrome around the panel in light
// and dark mode.
type ThemeColor struct {
	light, dark string
	problems    []error
}

// NewThemeColor returns the theme color color, a CSS color such as #fafaf9,
// in both modes.
func NewThemeColor(color string) *ThemeColor {
	c := &ThemeColor{light: color, dark: color}
	c.problems = append(c.problems, cssColorProblem(color)...)

	return c
}

// Dark sets the color in dark mode.
func (c *ThemeColor) Dark(color string) *ThemeColor {
	c.dark = color
	c.problems = append(c.problems, cssColorProblem(color)...)

	return c
}

// Any other value would break out of the attribute or the rule it goes in.
func cssColorProblem(color string) []error {
	if strings.TrimSpace(color) == "" || strings.ContainsAny(color, ";{}<>") {
		return []error{fmt.Errorf("%q isn't a CSS color: give one such as #fafaf9 or oklch(0.985 0.001 106)", color)}
	}

	return nil
}

// Font is a font family that replaces one of Halogen's, with the stylesheet
// that loads it.
type Font struct {
	family  string
	url     string
	problem error
}

// NewFont returns the font family, such as Lexend.
func NewFont(family string) *Font {
	font := &Font{family: family}
	if strings.TrimSpace(family) == "" || strings.ContainsAny(family, "\"'\\;{}<>") {
		font.problem = fmt.Errorf("%q isn't a font family: give its name, such as Lexend", family)
	}

	return font
}

// URL sets the stylesheet that loads the font's faces, such as
// /fonts/lexend.css or a web font's, which the panel's Content Security
// Policy must allow in style-src and font-src.
func (f *Font) URL(url string) *Font {
	f.url = url

	return f
}

var builtinColors = []string{"primary", "gray", "success", "warning", "danger", "info"}

// Colors are the colors that replace the default theme's, each derived from
// one brand color:
//
//	halogen.NewColors().Primary("#1447e6").Success("oklch(0.6 0.15 150)")
//
// A color takes the brand's hue and chroma into the five tokens that the
// renderer uses, in light and dark mode, where the solid and its hover
// soften the chroma: the solid of buttons, switches and selections, the
// text on it, its hover, the subtle background of badges and callouts, and
// its text on a page, a card or the subtle. Each starts
// at the default theme's lightness and moves until its text reads at 4.5:1
// and the primary color's focus ring and chart mark at 3:1 on the theme's
// surfaces. A color that isn't set keeps the theme's, and Register derives
// further colors beside the six, which builders name as custom:<name>.
type Colors struct {
	names    []string
	palettes []palette.Palette
	problems []error
}

// NewColors returns the default theme's colors, none of them replaced.
func NewColors() *Colors {
	return &Colors{}
}

// Primary sets the color of the panel's main actions, links and focus.
func (c *Colors) Primary(color string) *Colors { return c.set("primary", color) }

// Success sets the color of what succeeded.
func (c *Colors) Success(color string) *Colors { return c.set("success", color) }

// Warning sets the color of what needs care.
func (c *Colors) Warning(color string) *Colors { return c.set("warning", color) }

// Info sets the color of what informs.
func (c *Colors) Info(color string) *Colors { return c.set("info", color) }

// Danger sets the color of what destroys or failed.
func (c *Colors) Danger(color string) *Colors { return c.set("danger", color) }

// Gray sets the color of what is neutral.
func (c *Colors) Gray(color string) *Colors { return c.set("gray", color) }

// Register derives the color name, in kebab case, beside the six, which a
// builder names as custom:<name>.
func (c *Colors) Register(name, color string) *Colors {
	switch {
	case slices.Contains(builtinColors, name):
		c.problems = append(c.problems, fmt.Errorf("the color %s is one of the panel's own: set it with its own setter, such as %s", name, strings.ToUpper(name[:1])+name[1:]))
		return c
	case !names.IsKebab(name):
		c.problems = append(c.problems, fmt.Errorf("the color name %q isn't in kebab case: use lowercase letters and digits between single dashes, such as teal", name))
		return c
	}

	return c.set("custom-"+name, color)
}

func (c *Colors) set(token, color string) *Colors {
	derived, ok := palette.Of(color)
	if !ok {
		c.problems = append(c.problems, fmt.Errorf("%q isn't a brand color: give an opaque CSS color, such as #1447e6, royalblue, rgb(20 71 230) or oklch(0.505 0.2 268)", color))
		return c
	}
	if i := slices.Index(c.names, token); i >= 0 {
		c.names, c.palettes = slices.Delete(c.names, i, i+1), slices.Delete(c.palettes, i, i+1)
	}
	c.names, c.palettes = append(c.names, token), append(c.palettes, derived)

	return c
}

// registered are the colors beside the six.
func (c *Colors) registered() *Colors {
	kept := &Colors{}
	for i, name := range c.names {
		if strings.HasPrefix(name, "custom-") {
			kept.names, kept.palettes = append(kept.names, name), append(kept.palettes, c.palettes[i])
		}
	}

	return kept
}

func (c *Colors) declarations(dark bool) []string {
	var tokens []string
	for i, name := range c.names {
		tokens = append(tokens, c.palettes[i].Declarations(name, dark)...)
	}

	return tokens
}

var fontFallbacks = [3][2]string{
	{"sans", "ui-sans-serif, system-ui, sans-serif"},
	{"mono", "ui-monospace, SFMono-Regular, Menlo, monospace"},
	{"serif", "ui-serif, Georgia, Cambria, 'Times New Roman', Times, serif"},
}

func (l *panelLook) css() string {
	var root []string
	for i, font := range l.fonts {
		if font != nil {
			root = append(root, fmt.Sprintf("--font-%s:\"%s\", %s", fontFallbacks[i][0], font.family, fontFallbacks[i][1]))
		}
	}

	return styleSheet(root, l.colors)
}

// styleSheet is root, the declarations of both modes, with those of colors.
func styleSheet(root []string, colors *Colors) string {
	var dark []string
	var tones string
	if colors != nil {
		root = append(root, colors.declarations(false)...)
		dark = colors.declarations(true)
		for _, name := range colors.names {
			registered, ok := strings.CutPrefix(name, "custom-")
			if !ok {
				continue
			}
			var tone []string
			for _, suffix := range []string{"", "-foreground", "-text"} {
				tone = append(tone, "--tone"+suffix+":var(--custom-"+registered+suffix+")")
			}
			tones += ".custom-color-" + registered + "{" + strings.Join(tone, ";") + "}"
		}
	}
	if len(root) == 0 {
		return ""
	}
	css := ":root{" + strings.Join(root, ";") + "}"
	if len(dark) > 0 {
		css += ".dark{" + strings.Join(dark, ";") + "}"
	}

	return css + tones
}

// These tags stay outside Inertia's head, whose updates in the browser would remove them.
func (l *panelLook) head(ctx context.Context, brandName, path string, dark bool) template.HTML {
	var head strings.Builder
	attribute := html.EscapeString
	head.WriteString(`<link rel="icon" href="` + attribute(cmp.Or(l.favicon, brandIcon(brandName))) + `">`)
	if l.touchIcon != "" {
		head.WriteString(`<link rel="apple-touch-icon" href="` + attribute(l.touchIcon) + `">`)
	}
	if l.manifest {
		head.WriteString(`<link rel="manifest" href="` + attribute(path+"/manifest.webmanifest") + `">`)
	}
	// The bundle switches the color with the theme, from the two that the
	// tag carries.
	if color := l.themeColor; color != nil {
		content := color.light
		if dark {
			content = color.dark
		}
		head.WriteString(`<meta name="theme-color" content="` + attribute(content) + `" data-light="` + attribute(color.light) + `" data-dark="` + attribute(color.dark) + `">`)
	}
	for _, font := range l.fonts {
		if font != nil && font.url != "" {
			head.WriteString(`<link rel="stylesheet" href="` + attribute(font.url) + `">`)
		}
	}
	if css := l.css(); css != "" {
		nonce := ""
		if value := vite.CSPNonce(ctx); value != "" {
			nonce = ` nonce="` + attribute(value) + `"`
		}
		head.WriteString(`<style` + nonce + `>` + css + `</style>`)
	}

	return template.HTML(head.String()) //nolint:gosec // Every attribute is escaped, and the CSS's values were checked at boot.
}

// A letter as a reader sees it: a flag's two halves, or a character with its marks and what it's joined to. The
// standard library has no segmenter.
var firstLetter = regexp.MustCompile(`^(?:[\x{1F1E6}-\x{1F1FF}]{2}|.` + marks + `*(?:\x{200D}.` + marks + `*)*)`)

const marks = `[\p{M}\x{1F3FB}-\x{1F3FF}\x{E0020}-\x{E007F}]`

// The tab's icon of a panel that sets none: the sidebar's mark of the brand name, whose initials core's `initials` gives.
func brandIcon(brandName string) string {
	var initials strings.Builder
	words := strings.Fields(brandName)
	for _, word := range words[:min(len(words), 2)] {
		initials.WriteString(strings.ToUpper(firstLetter.FindString(word)))
	}
	svg := `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="8" fill="#151713"/><text x="16" y="16" dy=".35em" fill="#ffffff" font-family="ui-sans-serif,system-ui,sans-serif" font-size="16" font-weight="600" text-anchor="middle">` + html.EscapeString(initials.String()) + `</text></svg>`

	return "data:image/svg+xml;base64," + base64.StdEncoding.EncodeToString([]byte(svg))
}

type webManifest struct {
	Name       string         `json:"name"`
	ShortName  string         `json:"short_name"`
	StartURL   string         `json:"start_url"`
	Scope      string         `json:"scope"`
	Display    string         `json:"display"`
	Icons      []manifestIcon `json:"icons,omitempty"`
	ThemeColor string         `json:"theme_color,omitempty"`
}

type manifestIcon struct {
	Src   string `json:"src"`
	Sizes string `json:"sizes"`
}

func (p *panel) webManifest() webManifest {
	manifest := webManifest{Name: p.brandName, ShortName: p.brandName, StartURL: p.path, Scope: p.path, Display: "standalone"}
	if p.look.touchIcon != "" {
		manifest.Icons = []manifestIcon{{Src: p.look.touchIcon, Sizes: "180x180"}}
	}
	if p.look.themeColor != nil {
		manifest.ThemeColor = p.look.themeColor.light
	}

	return manifest
}

// A browser fetches the manifest without the user's cookies, so it is the same for everyone.
func (p *panel) showManifest(*web.Request) *web.Response {
	if !p.look.manifest {
		return web.Abort(http.StatusNotFound)
	}

	return web.JSON(p.webManifest()).WithHeader("Content-Type", "application/manifest+json")
}

// The cookies that the browser writes itself, which the panel reads as they are.
const (
	appearanceCookie = "appearance"
	schemeCookie     = "prefers_color_scheme"
	sidebarCookie    = "sidebar_state"
	schemeHint       = "Sec-CH-Prefers-Color-Scheme"
)

var plainCookies = []string{appearanceCookie, schemeCookie, sidebarCookie}

// The System choice follows the client hint, or else the cookie that the bundle wrote of the system's scheme.
func (l *panelLook) appearance(r *web.Request) (schema.ThemeMode, bool) {
	choice := schema.ThemeModeSystem
	if l.defaultMode != "" {
		choice = l.defaultMode
	}
	if cookie, err := r.Cookie(appearanceCookie); err == nil && !l.withoutSwitcher {
		switch mode := schema.ThemeMode(cookie.Value); mode {
		case schema.ThemeModeLight, schema.ThemeModeDark, schema.ThemeModeSystem:
			choice = mode
		}
	}
	switch choice {
	case schema.ThemeModeDark:
		return choice, true
	case schema.ThemeModeLight:
		return choice, false
	}
	if hint := r.Header.Get(schemeHint); hint != "" {
		return choice, strings.Trim(hint, `"`) == "dark"
	}
	scheme, err := r.Cookie(schemeCookie)

	return choice, err == nil && scheme.Value == "dark"
}

func (l *panelLook) sidebarSchema(r *web.Request) schema.Sidebar {
	var sidebar schema.Sidebar
	if l.sidebar != nil {
		sidebar = l.sidebar.schema
	}
	// The browser writes the cookie once the user opens or collapses the
	// sidebar.
	if cookie, err := r.Cookie(sidebarCookie); err == nil && sidebar.Collapsible != schema.SidebarCollapsibleNone {
		if isOpen, err := strconv.ParseBool(cookie.Value); err == nil {
			sidebar.IsCollapsed = new(!isOpen)
		}
	}

	return sidebar
}

func (p *panel) avatarOf(user auth.Authenticatable, attribute *string) *string {
	if p.look.userAvatar != nil {
		return p.look.userAvatar(user)
	}

	return attribute
}

func (p *panel) rootViewData(r *web.Request) {
	choice, dark := p.look.appearance(r)
	class := "h-full"
	if dark {
		class += " dark"
	}
	namespace := p.rendererBundle.vendorNamespace()
	stylesheet := assets.VendorURL(r, namespace, "app.css")
	if p.assets.theme != "" {
		stylesheet = assets.CurrentURL(r, p.assets.theme)
	}
	inertia.ViewData(r, "script", assets.VendorURL(r, namespace, "app.js"))
	inertia.ViewData(r, "fonts", assets.VendorURL(r, namespace, "fonts.css"))
	inertia.ViewData(r, "class", class)
	inertia.ViewData(r, "words", func(key string) string { return p.trans(r, key, nil) })
	inertia.ViewData(r, "idleLogout", p.idleLogoutReason(r))
	inertia.ViewData(r, "appearance", string(choice))
	inertia.ViewData(r, "head", func(component string, props map[string]any) rootHead {
		modules, stylesheets, hasOnDemand := p.assets.head(r, p.rendererBundle, shownOn(component, props))
		moduleLinks, own := p.stylesheetLinks(r, append(p.themeLinks(r), stylesheets...))
		return rootHead{Modules: modules, Stylesheets: moduleLinks, MarksModuleStylesheets: hasOnDemand, OwnStylesheets: own}
	})
	inertia.ViewData(r, "stylesheet", stylesheet)
	inertia.ViewData(r, "branding", p.look.head(r, p.brandName, p.basePath(), dark))
	links := func(files []string) []string {
		links := make([]string, len(files))
		for i, file := range files {
			// The URL that the entry's own import resolves to, with no ?id=,
			// so that the browser fetches each chunk once.
			links[i] = "/vendor/" + namespace + "/" + file
		}
		return links
	}
	// The messages come beside the bundle, since the app renders no page before it has them.
	inertia.ViewData(r, "preloads", func(component string) []string {
		return append([]string{p.catalogURL(r)}, links(p.assets.bundle.Preloads(component))...)
	})
	_, reloads := devServer(r)
	inertia.ViewData(r, "reloads", reloads)
	inertia.ViewData(r, "prefetches", func(component string) []string { return links(p.assets.bundle.Prefetches(component)) })
}

// rootHead is what the root view's head loads for a page: the import map and
// the preloads of the asset modules that it shows, the themes' and those
// modules' stylesheets, the meta before which the renderer links the
// stylesheets of a module that a later page loads, and the panel's own
// stylesheets, which come last so that the host's rules win.
type rootHead struct {
	Modules                template.HTML
	Stylesheets            []string
	MarksModuleStylesheets bool
	OwnStylesheets         []string
}

func askForScheme(res *web.Response) *web.Response {
	res.Header.Set("Accept-CH", schemeHint)
	vary := append(res.Header.Values("Vary"), schemeHint)
	res.Header.Set("Vary", strings.Join(vary, ", "))

	return res
}
