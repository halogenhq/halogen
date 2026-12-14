package halogen

import (
	"context"
	"fmt"
	"html"
	"html/template"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/urls"
	"go.laravel.com/view"
	"go.laravel.com/vite"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// panelLook is how the panel looks beyond its shell's props: its icons,
// theme, fonts, colors and stylesheet, the sidebar, the user menu's avatar,
// and the asset modules that it loads.
type panelLook[U any] struct {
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
	userAvatar      func(user *U) *string
	withoutUserMenu bool
	modules         []*AssetModule
}

// Favicon sets the icon of the panel's pages in the browser's tab, at url,
// such as /favicon.svg.
func (p *Panel[U]) Favicon(url string) *Panel[U] {
	p.checks.sets("Favicon")
	p.look.favicon = url

	return p
}

// TouchIcon sets the icon that a phone shows for the panel on its home
// screen, at url, such as /apple-touch-icon.png, a 180 px square PNG.
func (p *Panel[U]) TouchIcon(url string) *Panel[U] {
	p.checks.sets("TouchIcon")
	p.look.touchIcon = url

	return p
}

// Manifest serves a web app manifest at <panel>/manifest.webmanifest, of the
// brand name, the panel's path, the TouchIcon and the ThemeColor, so that the
// panel installs as an app of its own.
func (p *Panel[U]) Manifest() *Panel[U] {
	p.checks.sets("Manifest")
	p.look.manifest = true

	return p
}

// ThemeColor sets the color of the browser's chrome around the panel, such
// as a phone's status bar, in light and dark mode:
// halogen.NewThemeColor("#f8f9fb").Dark("#0d0e11"), the page's own.
func (p *Panel[U]) ThemeColor(color *ThemeColor) *Panel[U] {
	p.checks.sets("ThemeColor")
	p.look.themeColor = color
	if color != nil {
		for _, problem := range color.problems {
			p.checks.problem(problem)
		}
	}

	return p
}

// DefaultThemeMode sets the theme of a user who hasn't chosen one in the
// user menu: schema.ThemeModeSystem, which follows the system's color
// scheme, unless set.
func (p *Panel[U]) DefaultThemeMode(mode schema.ThemeMode) *Panel[U] {
	p.checks.sets("DefaultThemeMode")
	p.look.defaultMode = mode

	return p
}

// WithoutDarkMode shows every page light, without the user menu's theme
// choice.
func (p *Panel[U]) WithoutDarkMode() *Panel[U] {
	p.checks.sets("DefaultThemeMode")
	p.look.defaultMode, p.look.withoutSwitcher = schema.ThemeModeLight, true

	return p
}

// ForceDarkMode shows every page dark, without the user menu's theme choice.
func (p *Panel[U]) ForceDarkMode() *Panel[U] {
	p.checks.sets("DefaultThemeMode")
	p.look.defaultMode, p.look.withoutSwitcher = schema.ThemeModeDark, true

	return p
}

// WithoutThemeSwitcher leaves the theme choice out of the user menu, so that
// every page has the DefaultThemeMode, whatever a user chose before.
func (p *Panel[U]) WithoutThemeSwitcher() *Panel[U] {
	p.checks.sets("WithoutThemeSwitcher")
	p.look.withoutSwitcher = true

	return p
}

// Font sets the panel's text in font instead of Inter:
// halogen.NewFont("Lexend").URL("/fonts/lexend.css").
func (p *Panel[U]) Font(font *Font) *Panel[U] {
	p.checks.sets("Font")
	return p.setFont(0, font)
}

// MonoFont sets code, slugs and other monospaced text in font instead of
// JetBrains Mono.
func (p *Panel[U]) MonoFont(font *Font) *Panel[U] {
	p.checks.sets("MonoFont")
	return p.setFont(1, font)
}

// SerifFont sets the theme's serif font, the system's serif unless set.
func (p *Panel[U]) SerifFont(font *Font) *Panel[U] {
	p.checks.sets("SerifFont")
	return p.setFont(2, font)
}

func (p *Panel[U]) setFont(kind int, font *Font) *Panel[U] {
	p.look.fonts[kind] = font
	if font != nil && font.problem != nil {
		p.checks.problem(font.problem)
	}

	return p
}

// Colors replaces the default theme's colors with those that colors derives
// from brand colors.
func (p *Panel[U]) Colors(colors *Colors) *Panel[U] {
	p.checks.sets("Colors")
	p.look.colors = colors
	if colors != nil {
		for _, problem := range colors.problems {
			p.checks.problem(problem)
		}
	}

	return p
}

// Theme loads the host's theme at url, a path of the public directory such
// as /build/halogen/theme.css, in place of the renderer's stylesheet: the
// stylesheet that compiles the renderer's with the host's own utilities.
// The page loads it at its content hash,
// which joins the panel's Inertia version. The panel fails to boot when the
// public directory has no file there.
func (p *Panel[U]) Theme(url string) *Panel[U] {
	p.checks.sets("Theme")
	if !strings.HasPrefix(url, "/") || strings.HasPrefix(url, "//") || strings.ContainsAny(url, "?#") {
		p.checks.problem(fmt.Errorf("the theme %q isn't a path of the public directory, such as /build/halogen/theme.css, whose file the panel hashes: compile it there", url))
	}
	p.look.theme = url

	return p
}

// UserAvatarFunc sets the URL of a user's avatar in the user menu, such as
// one that their stored portrait's path gives, or nil for their initials.
// Without it, the panel shows their avatar_url attribute.
func (p *Panel[U]) UserAvatarFunc(avatar func(user *U) *string) *Panel[U] {
	p.checks.sets("UserAvatarFunc")
	p.look.userAvatar = avatar

	return p
}

// WithoutUserMenu leaves out the user menu, its items, theme choice and
// logout with it.
func (p *Panel[U]) WithoutUserMenu() *Panel[U] {
	p.look.withoutUserMenu = true

	return p
}

// ThemeColor is the color of the browser's chrome around the panel in light
// and dark mode.
type ThemeColor struct {
	light, dark string
	problems    []error
}

// NewThemeColor returns the theme color color, a CSS color such as #f8f9fb,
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

// cssColorProblem refuses a value that no CSS color is, which would break
// out of the attribute or the rule it goes in.
func cssColorProblem(color string) []error {
	if strings.TrimSpace(color) == "" || strings.ContainsAny(color, ";{}<>") {
		return []error{fmt.Errorf("%q isn't a CSS color: give one such as #f8f9fb or oklch(0.982 0.003 265)", color)}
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

// builtinColors are the six colors that every panel has, which no
// registered color takes.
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
	palettes []palette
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
	brand, ok := parseBrandColor(color)
	if !ok {
		c.problems = append(c.problems, fmt.Errorf("%q isn't a brand color: give an opaque CSS color, such as #1447e6, royalblue, rgb(20 71 230) or oklch(0.505 0.2 268)", color))
		return c
	}
	if i := slices.Index(c.names, token); i >= 0 {
		c.names, c.palettes = slices.Delete(c.names, i, i+1), slices.Delete(c.palettes, i, i+1)
	}
	c.names, c.palettes = append(c.names, token), append(c.palettes, derivePalette(brand))

	return c
}

// declarations returns the tokens of the colors in light or dark mode, as
// CSS declarations.
func (c *Colors) declarations(dark bool) []string {
	var tokens []string
	for i, name := range c.names {
		shades := c.palettes[i].light
		if dark {
			shades = c.palettes[i].dark
		}
		tokens = append(tokens,
			"--"+name+":"+shades.solid.String(),
			"--"+name+"-foreground:"+shades.foreground.String(),
			"--"+name+"-hover:"+shades.hover.String(),
			"--"+name+"-subtle:"+shades.subtle.String(),
			"--"+name+"-text:"+shades.text.String(),
		)
		if name == "primary" {
			tokens = append(tokens, "--ring:"+shades.ring.String(), "--chart-1:"+shades.chart.String())
		}
	}

	return tokens
}

// fontFallbacks are the families that each of the fonts falls back to.
var fontFallbacks = [3][2]string{
	{"sans", "ui-sans-serif, system-ui, sans-serif"},
	{"mono", "ui-monospace, SFMono-Regular, Menlo, monospace"},
	{"serif", "ui-serif, Georgia, Cambria, 'Times New Roman', Times, serif"},
}

// css returns the rules that set the fonts' and the colors' tokens under
// :root and .dark, and each registered color's tone, or "" without either.
func (l *panelLook[U]) css() string {
	var root, dark []string
	for i, font := range l.fonts {
		if font != nil {
			root = append(root, fmt.Sprintf("--font-%s:\"%s\", %s", fontFallbacks[i][0], font.family, fontFallbacks[i][1]))
		}
	}
	var tones string
	if l.colors != nil {
		root = append(root, l.colors.declarations(false)...)
		dark = l.colors.declarations(true)
		for _, name := range l.colors.names {
			registered, ok := strings.CutPrefix(name, "custom-")
			if !ok {
				continue
			}
			var tone []string
			for _, suffix := range []string{"", "-foreground", "-hover", "-subtle", "-text"} {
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

// head returns the tags that the first page's head adds after the page's
// stylesheet, so that the fonts and the colors override its tokens, and the
// page's icons and theme color in the mode it paints in. They stay outside
// Inertia's head, whose updates in the browser would remove them.
func (l *panelLook[U]) head(ctx context.Context, path string, dark bool) template.HTML {
	var head strings.Builder
	attribute := html.EscapeString
	if l.favicon != "" {
		head.WriteString(`<link rel="icon" href="` + attribute(l.favicon) + `">`)
	}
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

// webManifest is a panel's web app manifest, in the order that the
// browser reads it.
type webManifest struct {
	Name       string         `json:"name"`
	ShortName  string         `json:"short_name"`
	StartURL   string         `json:"start_url"`
	Scope      string         `json:"scope"`
	Display    string         `json:"display"`
	Icons      []manifestIcon `json:"icons,omitempty"`
	ThemeColor string         `json:"theme_color,omitempty"`
}

// manifestIcon is an icon of a web app manifest.
type manifestIcon struct {
	Src   string `json:"src"`
	Sizes string `json:"sizes"`
}

// webManifest returns the panel's web app manifest.
func (p *Panel[U]) webManifest() webManifest {
	manifest := webManifest{Name: p.brandName, ShortName: p.brandName, StartURL: p.path, Scope: p.path, Display: "standalone"}
	if p.look.touchIcon != "" {
		manifest.Icons = []manifestIcon{{Src: p.look.touchIcon, Sizes: "180x180"}}
	}
	if p.look.themeColor != nil {
		manifest.ThemeColor = p.look.themeColor.light
	}

	return manifest
}

// showManifest answers GET <panel>/manifest.webmanifest with the panel's
// web app manifest, which a browser fetches without the user's cookies, so
// it is the same for everyone, or 404 for a panel without Manifest.
func (p *Panel[U]) showManifest(*web.Request) *web.Response {
	if !p.look.manifest {
		return web.Abort(http.StatusNotFound)
	}

	return web.JSON(p.webManifest()).WithHeader("Content-Type", "application/manifest+json")
}

// The cookies that the browser writes for the panel's pages, which the
// panel reads as they are: the user menu's Light, Dark or System choice, the
// system's color scheme as the bundle last found it, for the System choice
// where the browser sends no client hint, and whether the user collapsed
// the sidebar.
const (
	appearanceCookie = "appearance"
	schemeCookie     = "prefers_color_scheme"
	sidebarCookie    = "sidebar_state"
	// schemeHint is the client hint of the system's color scheme.
	schemeHint = "Sec-CH-Prefers-Color-Scheme"
)

// plainCookies are the cookies that the browser writes, which the panel's
// EncryptCookies leaves as they are.
var plainCookies = []string{appearanceCookie, schemeCookie, sidebarCookie}

// appearance returns the user's choice and whether the page renders dark:
// the appearance cookie's choice, or else the panel's default mode, which
// alone counts without the theme switcher. The System choice follows the
// client hint, or else the scheme cookie that the bundle wrote.
func (l *panelLook[U]) appearance(r *web.Request) (schema.ThemeMode, bool) {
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

// sidebarSchema returns the sidebar as the user's page receives it,
// collapsed when its cookie says so.
func (l *panelLook[U]) sidebarSchema(r *web.Request) schema.Sidebar {
	if l.sidebar == nil {
		return schema.Sidebar{}
	}
	sidebar := l.sidebar.schema
	// The browser writes the cookie, false once the user collapses the
	// sidebar.
	if cookie, err := r.Cookie(sidebarCookie); err == nil && cookie.Value == "false" && sidebar.Collapsible != schema.SidebarCollapsibleNone {
		sidebar.IsCollapsed = new(true)
	}

	return sidebar
}

// shareLook gives panel what the panel's look adds to its prop: the theme's
// default mode and switcher, the sidebar, and the asset modules that the
// page loads.
func (p *Panel[U]) shareLook(r *web.Request, panel *schema.Panel) {
	if p.look.defaultMode != "" && p.look.defaultMode != schema.ThemeModeSystem {
		panel.DefaultThemeMode = p.look.defaultMode
	}
	if p.look.withoutSwitcher {
		panel.WithoutThemeSwitcher = new(true)
	}
	panel.Sidebar = p.look.sidebarSchema(r)
	if p.assets != nil && len(p.assets.modules) > 0 {
		panel.AssetModules = p.assets.moduleURLs(r)
	}
}

// avatarOf returns the URL of user's avatar, as UserAvatarFunc gives it, or
// else their avatar_url attribute.
func (p *Panel[U]) avatarOf(user *U, attribute *string) *string {
	if p.look.userAvatar != nil {
		return p.look.userAvatar(user)
	}

	return attribute
}

// rootView gives the root view what it reads beside the page: the
// renderer's vendor namespace, the theme's class and the user's choice, the
// asset modules' import map and stylesheets, the host's theme, the
// branding's tags and the chunks that the page preloads. It answers with
// the client hint that the System choice follows.
func (p *Panel[U]) rootViewData(r *web.Request) {
	choice, dark := p.look.appearance(r)
	class := "h-full"
	if dark {
		class += " dark"
	}
	namespace := vendorNamespace(p.renderer)
	modules, stylesheets := p.assets.head(r, p.renderer)
	stylesheet := view.VendorAsset(r, namespace, "app.css")
	if p.assets.theme != "" {
		stylesheet = p.assets.theme
	}
	inertia.ViewData(r, "assets", namespace)
	inertia.ViewData(r, "class", class)
	inertia.ViewData(r, "appearance", string(choice))
	inertia.ViewData(r, "modules", modules)
	inertia.ViewData(r, "stylesheet", stylesheet)
	inertia.ViewData(r, "stylesheets", p.stylesheetLinks(append(p.themeLinks(r), stylesheets...)))
	inertia.ViewData(r, "branding", p.look.head(r, p.path, dark))
	inertia.ViewData(r, "preloads", func(component string) []string {
		files := p.assets.bundle.preloads(component)
		links := make([]string, len(files))
		for i, file := range files {
			// The URL that the entry's own import resolves to, with no ?id=,
			// so that the browser fetches each chunk once.
			links[i] = urls.To(r, "vendor/"+namespace+"/"+file)
		}
		return links
	})
}

// askForScheme asks the browser for the client hint of the system's color
// scheme on the next requests, which the System choice follows, and tells
// caches that the page varies with it.
func askForScheme(res *web.Response) *web.Response {
	res.Header.Set("Accept-CH", schemeHint)
	vary := append(res.Header.Values("Vary"), schemeHint)
	res.Header.Set("Vary", strings.Join(vary, ", "))

	return res
}
