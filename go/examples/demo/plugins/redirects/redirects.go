// Package redirects is the Redirects plugin of Halogen panels: renamed posts
// keep their old links. A post's slug follows its title, so each rename
// moves the post to a new link, and the plugin keeps the old one as a
// Redirect to the new, which the website answers with. Editors manage the
// redirects, add their own and check where a reader's link leads. A writer
// reads, under the heading of the post they edit, that a rename keeps the
// old link working, with the post's own old links, and an editor reads at
// the end of the sidebar's navigation how many redirects lead to a post that
// no longer exists, with the list of them to download.
//
// The plugin knows nothing of the application's models. The application's
// user implements User, which says who keeps and who reads the links, and
// a PostLinks says which field a post's link follows, how the website slugs
// it and which posts it serves; then the application adds the plugin to its
// panel:
//
//	halogen.NewPanel("admin", policies.ViewPanel()).
//		Resources(posts).
//		Plugins(redirects.New[models.User](posts, postLinks{}).Cluster(Website))
//
// The panel that adds it installs the rest: the plugin's migration, the
// listeners that keep a renamed post's old link, and its configuration,
// read from the environment. A redirect keeps its post's key in post_id,
// which the plugin's table can't constrain, since it knows no posts table:
// the application adds the foreign key in a migration of its own, which
// removes a deleted post's kept links with it.
package redirects

import (
	"context"
	"embed"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"net/http"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	"redirects/migrations"
)

//go:embed all:dist
var dist embed.FS

// bundle is the plugin's asset module and the files it imports, the same
// files as the Rust crate's dist, which the panel serves at
// /vendor/redirects/. fs.Sub fails only on a path that isn't valid, which
// this one is.
var bundle, _ = fs.Sub(dist, "dist")

// User is what the plugin needs of the application's user: who keeps the
// website's links and who reads them.
type User interface {
	auth.Authenticatable
	// CanKeepLinks reports whether the user adds, changes and removes
	// redirects.
	CanKeepLinks() bool
	// CanReadLinks reports whether the user reads the redirects and checks
	// where a reader's link leads.
	CanReadLinks() bool
}

// PostLinks is what the plugin needs of the application's posts, which the
// website serves at the plugin's post path, each at the slug of one of its
// fields: the plugin keeps a post's old link when a save of the posts'
// resource changes that field, and lists them in its banner on the post's
// edit page.
type PostLinks interface {
	// TitleField returns the column whose slug ends a post's link, such as
	// title.
	TitleField() string
	// Slug returns the slug of a post titled title, as the application
	// writes it: Laravel for Go's str.Slug splits a word where Laravel's
	// Str::slug drops the character (LG14), so the plugin takes the
	// application's rule rather than guess it.
	Slug(title string) string
	// Slugs returns the slugs of the posts that the website serves, which
	// the redirects that lead nowhere miss.
	Slugs(ctx context.Context) ([]string, error)
}

// Config is the plugin's settings, which the deploy sets.
type Config struct {
	// PostPath is where the website serves a post, before its slug, from
	// REDIRECTS_POST_PATH, /posts/ by default.
	PostPath string
	// SearchConsoleProperty is the website's Search Console property, whose
	// crawl errors list the links that readers no longer reach, from
	// REDIRECTS_SEARCH_CONSOLE_PROPERTY, https://theforge.example/ by
	// default.
	SearchConsoleProperty string
}

// Plugin keeps the old links of the posts of the application's resource,
// with the Redirect resource, the Check a link page and a link to Search
// Console, where editors find the links that readers fail to reach. Its
// setters hold what the application decides in code for one panel.
type Plugin[U User] struct {
	posts halogen.PanelResource[U]
	links PostLinks
	// cluster or group files the plugin's resource, page and link.
	cluster *halogen.Cluster
	group   any
	// panel is the ID of the panel that registered the plugin.
	panel string
	// config is the configuration that the plugin read as it installed,
	// nil when another panel's value installed it.
	config *Config
}

// New returns the plugin over posts, the application's resource of the
// website's posts as the panel registers it, whose links links describes.
func New[U User](posts halogen.PanelResource[U], links PostLinks) *Plugin[U] {
	return &Plugin[U]{posts: posts, links: links}
}

// Cluster files the redirects and Check a link in the application's
// cluster, under its path and in its sub-navigation, and the link to Search
// Console under the cluster's sidebar group.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.cluster, p.group = cluster, nil
	if label := cluster.GroupLabel(); label != "" {
		p.group = label
	}

	return p
}

// NavigationGroup files the redirects, Check a link and the link to Search
// Console under the application's sidebar group labeled label, words or a
// catalog's label. Without it or Cluster, they lead the sidebar.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.cluster, p.group = nil, label

	return p
}

// ID returns the plugin's ID, the Rust crate's, which names its asset
// module's vendor namespace.
func (*Plugin[U]) ID() string { return "redirects" }

// Schema returns the version of the schema that the bundle in dist was
// built for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// Install reads the plugin's settings from the application's environment,
// and adds the redirects table and the listeners that keep a renamed post's
// old link in the save's transaction, once for the application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	env := app.Env()
	config := &Config{
		PostPath:              env.String("REDIRECTS_POST_PATH", "/posts/"),
		SearchConsoleProperty: env.String("REDIRECTS_SEARCH_CONSOLE_PROPERTY", "https://theforge.example/"),
	}
	if path := config.PostPath; !strings.HasPrefix(path, "/") || !strings.HasSuffix(path, "/") || strings.ContainsAny(path, "?#") {
		return fmt.Errorf("REDIRECTS_POST_PATH %q isn't a path that ends before a post's slug, such as /posts/", path)
	}
	p.config = config
	app.Services(config)
	app.Migrations(migrations.All...)
	posts := p.posts.Labels().Slug
	app.Listeners(
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.RecordUpdated) error {
			return p.keepOldPostLink(ctx, posts, e)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.RecordCreated) error {
			return p.reserveOldLinks(ctx, posts, e)
		}),
	)

	return nil
}

// Register adds the Redirect resource and Check a link where the
// application files them, the link to Search Console, the banner of a
// post's edit page, the editors' notice and its download, and the asset
// module that draws them.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	p.panel = panel.ID()
	resource, page := redirectResource[U](), checkLinkPage[U]()
	searchConsole := navigation.NewItem[U]("Search Console").
		URLFunc(func(ctx context.Context, _ *U) (string, error) {
			return "https://search.google.com/search-console/index?resource_id=" + configOf(ctx).SearchConsoleProperty, nil
		}).
		OpenURLInNewTab().
		Icon("search-check").
		VisibleFor(Create[U])
	switch group := p.group.(type) {
	case string:
		searchConsole.Group(group)
	case i18n.Label:
		searchConsole.Group(group)
	}
	if p.cluster != nil {
		resource.Cluster(p.cluster)
		page.Cluster(p.cluster)
	} else {
		switch group := p.group.(type) {
		case string:
			resource.NavigationGroup(group)
			page.NavigationGroup(group)
		case i18n.Label:
			resource.NavigationGroup(group)
			page.NavigationGroup(group)
		}
	}
	panel.
		Resources(resource).
		Pages(page).
		NavigationItems(searchConsole).
		RenderHooks(
			halogen.NewRenderHook[U](schema.RenderHookPageHeaderHeadingAfter, "RedirectsNotice").
				PropsFunc(func(ctx context.Context, _ *U, page halogen.HookPage) (any, error) {
					return p.notice(ctx, page)
				}).
				Resources(p.posts).
				Pages(schema.PageComponentResourcesEdit),
			halogen.NewRenderHook[U](schema.RenderHookSidebarNavEnd, "BrokenLinksNotice").
				PropsFunc(func(ctx context.Context, _ *U, _ halogen.HookPage) (any, error) {
					return p.brokenLinksNotice(ctx)
				}).
				VisibleFor(Create[U]),
		).
		AuthenticatedRoutes(func(route *routing.Router) {
			route.Get("/redirects/broken-links", p.downloadBrokenLinks).Name(brokenLinksRoute)
		}).
		AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "redirects", bundle, "redirects.js").
			Components("RedirectsNotice", "BrokenLinksNotice").
			Stylesheets("redirects.css").
			Schema(1))
}

// Boot refuses to start with a post path under the panel's own path on the
// website's host, where the panel answers rather than the website, which
// would keep every rename's old link as a redirect into the panel. Only the
// value that installed holds the configuration.
func (p *Plugin[U]) Boot(panel halogen.PanelInfo) error {
	if p.config == nil || panel.Domain != "" {
		return nil
	}
	if path := p.config.PostPath; strings.HasPrefix(path, strings.TrimSuffix(panel.Path, "/")+"/") {
		return fmt.Errorf("REDIRECTS_POST_PATH %q is under the panel's path %q, where the panel answers rather than the website: choose a path outside it, such as /posts/", path, panel.Path)
	}

	return nil
}

// NoticeProps is what RedirectsNotice, the banner under the heading of a
// post's edit page, receives as props, which
// resources/js/halogen/redirects-notice.schema.json describes.
type NoticeProps struct {
	// PostPath is where the website serves a post, before its slug.
	PostPath string `json:"postPath"`
	// OldLinks are the old links of the post whose edit page it heads,
	// oldest first, which still lead to it.
	OldLinks []string `json:"oldLinks"`
}

// notice returns the banner's props on page, a post's edit page, which each
// visit computes: the old links that the post kept, read once the page read
// the post under its policy.
func (p *Plugin[U]) notice(ctx context.Context, page halogen.HookPage) (NoticeProps, error) {
	props := NoticeProps{PostPath: configOf(ctx).PostPath, OldLinks: []string{}}
	postID := keyOf(page.RecordKey)
	if postID == nil {
		return props, nil
	}
	links, err := model.Query[Redirect]().WhereEq("post_id", *postID).OrderBy("id").Pluck[string](ctx, "from_path")
	if len(links) > 0 {
		props.OldLinks = links
	}

	return props, err
}

// keepOldPostLink keeps the old link of a post whose title, and with it its
// slug, a save of the resource posts changed, in the save's transaction.
func (p *Plugin[U]) keepOldPostLink(ctx context.Context, posts string, e halogen.RecordUpdated) error {
	if e.Resource != posts {
		return nil
	}
	change, ok := e.Change(p.links.TitleField())
	if !ok {
		return nil
	}
	var old, title string
	if json.Unmarshal(change.Old, &old) != nil || json.Unmarshal(change.New, &title) != nil {
		return nil
	}
	from, to := p.postLink(ctx, old), p.postLink(ctx, title)
	if from == to {
		return nil
	}

	return keep(ctx, keyOf(e.Key), from, to)
}

// reserveOldLinks refuses a new post of the resource posts a link that
// leads elsewhere, in the save's transaction.
func (p *Plugin[U]) reserveOldLinks(ctx context.Context, posts string, e halogen.RecordCreated) error {
	if e.Resource != posts {
		return nil
	}
	change, ok := e.Change(p.links.TitleField())
	if !ok {
		return nil
	}
	var title string
	if json.Unmarshal(change.New, &title) != nil {
		return nil
	}

	return claim(ctx, keyOf(e.Key), p.postLink(ctx, title))
}

// postLink returns where the website serves the post titled title.
func (p *Plugin[U]) postLink(ctx context.Context, title string) string {
	return configOf(ctx).PostPath + p.links.Slug(title)
}

// keep leads from to to: the links that led to from lead to to directly, so
// that a reader takes one redirect, and to, a live link again, leads nowhere
// else. An editor's redirect of from stays as the editor set it.
func keep(ctx context.Context, postID *int64, from, to string) error {
	if err := claim(ctx, postID, to); err != nil {
		return err
	}
	if _, err := model.Query[Redirect]().WhereEq("to_path", from).Update(ctx, db.Values{"to_path": to}); err != nil {
		return err
	}
	kept, err := model.Query[Redirect]().WhereEq("from_path", from).Exists(ctx)
	if err != nil || kept {
		return err
	}

	return model.Create(ctx, &Redirect{PostID: postID, FromPath: from, ToPath: to, Status: StatusMovedPermanently})
}

// claim gives the post postID the link path, which stops leading elsewhere
// when it is the post's own old link. Another post's old link, or an
// editor's redirect, refuses it: its readers would land on this post, and
// only an editor changes where a link leads.
func claim(ctx context.Context, postID *int64, path string) error {
	redirect, err := model.Query[Redirect]().WhereEq("from_path", path).First(ctx)
	switch {
	case db.IsNotFound(err):
		return nil
	case err != nil:
		return err
	case redirect.PostID == nil || postID == nil || *redirect.PostID != *postID:
		return web.Errorf(http.StatusConflict, "The address \"%s\" is an old link that leads to %s. Choose another title.", path, redirect.ToPath)
	}
	_, err = model.Query[Redirect]().WhereEq("id", redirect.ID).Delete(ctx)

	return err
}

// keyOf returns the post's key that a write event or a hook's page carries,
// or nil for a key that isn't an integer.
func keyOf(key any) *int64 {
	switch key := key.(type) {
	case int64:
		return &key
	case int:
		id := int64(key)
		return &id
	}

	return nil
}
