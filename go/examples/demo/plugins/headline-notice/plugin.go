// Package headlinenotice is the Headline notice plugin of The Forge. Under
// the heading of the post that they edit, a writer reads that a better
// headline breaks no link, with the old links that the post kept. The editors
// get a link to the website's Search Console property, which lists the links
// that readers fail to reach.
//
// It builds on the Redirects plugin, whose OfKey gives a post's old links.
// The application adds both to its panel, this one over the resource of its
// posts as the panel registers it:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Resources(posts).
//		Plugins(
//			redirects.New[models.User]().Owner[models.Post](),
//			headlinenotice.New(posts),
//		)
package headlinenotice

import (
	"context"
	"embed"
	"fmt"
	"io/fs"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	redirects "github.com/halogenhq/halogen-redirects/go"
)

//go:embed dist
var dist embed.FS

//go:embed lang/*.json
var langFiles embed.FS

var (
	bundle, _       = fs.Sub(dist, "dist")
	translations, _ = fs.Sub(langFiles, "lang")
)

// Config is the plugin's settings, which the deploy sets.
type Config struct {
	// PostPath is where the website serves a post, before its slug, from
	// HEADLINE_NOTICE_POST_PATH, /read/ by default.
	PostPath string
	// SearchConsoleProperty is the website's Search Console property, from
	// HEADLINE_NOTICE_SEARCH_CONSOLE_PROPERTY, https://theforge.example/ by
	// default.
	SearchConsoleProperty string
}

func configOf(ctx context.Context) *Config { return laravel.ServicesOf[*Config](ctx) }

// Plugin is the banner over the posts M of the panel's users U.
type Plugin[M redirects.HasLink, U redirects.User] struct {
	posts *halogen.Resource[M, U]
	group *i18n.Label
}

// New returns the plugin over posts, the application's resource of its posts.
func New[M redirects.HasLink, U redirects.User](posts *halogen.Resource[M, U]) *Plugin[M, U] {
	return &Plugin[M, U]{posts: posts}
}

// NavigationGroup files the link to Search Console under the application's
// sidebar group labeled label.
func (p *Plugin[M, U]) NavigationGroup(label i18n.Label) *Plugin[M, U] {
	p.group = &label

	return p
}

// ID returns the plugin's ID, which names its asset module's vendor
// namespace.
func (*Plugin[M, U]) ID() string { return "headline-notice" }

// Schema returns the version of the schema that the bundle in dist was built
// for, which its asset module lists too.
func (*Plugin[M, U]) Schema() int { return 1 }

// Install reads the plugin's settings and adds its translations. It refuses a
// post path that the banner can't show in front of a slug.
func (p *Plugin[M, U]) Install(app *laravel.Registrar) error {
	config := &Config{
		PostPath:              app.Env().String("HEADLINE_NOTICE_POST_PATH", "/read/"),
		SearchConsoleProperty: app.Env().String("HEADLINE_NOTICE_SEARCH_CONSOLE_PROPERTY", "https://theforge.example/"),
	}
	if path := config.PostPath; !strings.HasPrefix(path, "/") || !strings.HasSuffix(path, "/") || strings.ContainsAny(path, "?#") {
		return fmt.Errorf("HEADLINE_NOTICE_POST_PATH %q isn't a path that ends before a post's slug, such as /read/", path)
	}
	app.Services(config)
	app.Translations(translations)

	return nil
}

// Register adds the banner, the link to Search Console and the asset module
// that draws the banner.
func (p *Plugin[M, U]) Register(panel *halogen.Panel[U]) {
	searchConsole := navigation.NewItem("Search Console").
		URLFunc(func(ctx context.Context, _ *U) (string, error) {
			return "https://search.google.com/search-console/index?resource_id=" + configOf(ctx).SearchConsoleProperty, nil
		}).
		OpenURLInNewTab().
		Icon(schema.IconSearchCheck).
		VisibleFor(managesRedirects[U])
	if p.group != nil {
		searchConsole.Group(*p.group)
	}
	panel.
		NavigationItems(searchConsole).
		RenderHooks(halogen.For[U]().NewRenderHook(schema.RenderHookPageHeaderHeadingAfter, "HeadlineNotice").
			PropsFunc(func(ctx context.Context, _ *U, page halogen.HookPage) (any, error) { return banner[M](ctx, page) }).
			Resources(p.posts).
			Pages(schema.PageComponentResourcesEdit)).
		AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "headline-notice", bundle, "headline-notice.js").
			Components("HeadlineNotice").
			Stylesheets("headline-notice.css").
			Schema(1))
}

func managesRedirects[U redirects.User]() auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		if (*user).CanManageRedirects() {
			return nil
		}

		return auth.Deny("")
	}
}

// Props is what HeadlineNotice, the banner under the heading of a post's edit
// page, receives as props, which
// resources/js/halogen/headline-notice.schema.json describes.
type Props struct {
	// PostPath is where the website serves a post, before its slug.
	PostPath string `json:"postPath"`
	// OldLinks are the old links of the post whose edit page it heads, oldest
	// first, which still lead to it.
	OldLinks []string `json:"oldLinks"`
	// Kept says that a renamed post keeps its old links, in the user's
	// language, with :path for PostPath.
	Kept string `json:"kept"`
	// OldLinksLead says that the post's old links lead to it, in the user's
	// language, with :links for OldLinks.
	OldLinksLead string `json:"oldLinksLead"`
}

// Read once the page read the post under its policy.
func banner[M redirects.HasLink](ctx context.Context, page halogen.HookPage) (Props, error) {
	props := Props{
		PostPath:     configOf(ctx).PostPath,
		OldLinks:     []string{},
		Kept:         lang.Get(ctx, "Renamed posts keep their old :path links."),
		OldLinksLead: lang.Get(ctx, "This post's old links lead here: :links."),
	}
	if page.RecordKey == nil {
		return props, nil
	}
	kept, err := redirects.OfKey[M](ctx, page.RecordKey)
	for _, redirect := range kept {
		props.OldLinks = append(props.OldLinks, redirect.FromPath)
	}

	return props, err
}
