// Package redirects is the Redirects plugin of Halogen panels: renamed posts
// keep their old links. A post's slug follows its title, so each rename
// moves the post to a new link, and the plugin keeps the old one as a
// Redirect to the new, which Answer gives the website to answer with.
// Editors manage the redirects, add their own and check where a reader's
// link leads. A writer
// reads, under the heading of the post they edit, that a rename keeps the
// old link working, with the post's own old links, and an editor reads at
// the end of the sidebar's navigation how many redirects lead to a post that
// no longer exists, with the list of them to download.
//
// The plugin knows nothing of the application's models. The application's
// user implements User, which says who keeps and who reads the links, and
// a PostLinks says which field a post's link follows, how the link ends and
// which links the website serves; then the application adds the plugin to its
// panel:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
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
	"strconv"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/lang"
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

//go:embed lang/*.json
var langFiles embed.FS

var translations, _ = fs.Sub(langFiles, "lang")

// A copy of examples/forge/plugins/redirects/dist. fs.Sub fails only on a path that isn't valid, which this one is.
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
// website serves at the plugin's post path, each at an ending that follows
// one of its fields: the plugin keeps a post's old link when a save of the
// posts' resource changes that field, and lists them in its banner on the
// post's edit page.
type PostLinks interface {
	// TitleField returns the column that a post's link follows, such as
	// title.
	TitleField() string
	// LinkEnding returns what follows the post path in the link of the post
	// whose key is id once it is titled title, such as its slug.
	LinkEnding(ctx context.Context, id int64, title string) (string, error)
	// LinkEndings returns the endings of the links of every post, which the
	// redirects that lead nowhere miss.
	LinkEndings(ctx context.Context) ([]string, error)
	// Titles returns the titles of the posts whose keys are ids, by key,
	// which the list of the redirects shows beside the links that each post
	// kept.
	Titles(ctx context.Context, ids []int64) (map[int64]string, error)
}

// Config is the plugin's settings, which the deploy sets.
type Config struct {
	// PostPath is where the website serves a post, before its ending, from
	// REDIRECTS_POST_PATH, /read/ by default.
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
	posts     halogen.PanelResource[U]
	links     PostLinks
	placement halogen.Placement
	panel     string
	policy    policy[U]
}

// New returns the plugin over posts, the application's resource of the
// website's posts as the panel registers it, whose links links describes.
func New[U User](posts halogen.PanelResource[U], links PostLinks) *Plugin[U] {
	return &Plugin[U]{posts: posts, links: links, policy: newPolicy[U]()}
}

// Cluster files the redirects and Check a link in the application's
// cluster, under its path and in its sub-navigation, and the link to Search
// Console under the cluster's sidebar group.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the redirects, Check a link and the link to Search
// Console under the application's sidebar group labeled label. Without it or Cluster, they lead the sidebar.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, the Rust crate's, which names its asset
// module's vendor namespace.
func (*Plugin[U]) ID() string { return "redirects" }

// Schema returns the version of the schema that the bundle in dist was
// built for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// Install reads the plugin's settings from the application's environment,
// and adds the redirects table, the plugin's Vietnamese and the listeners that keep a renamed post's
// old link in the save's transaction, once for the application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	settings := configFrom(app.Env())
	if path := settings.PostPath; !strings.HasPrefix(path, "/") || !strings.HasSuffix(path, "/") || strings.ContainsAny(path, "?#") {
		return fmt.Errorf("REDIRECTS_POST_PATH %q isn't a path that ends before a post's slug, such as /read/", path)
	}
	app.Services(settings)
	app.Migrations(migrations.All...)
	app.Translations(translations)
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
	resource, page := redirectResource(p.policy), checkLinkPage(p.policy)
	searchConsole := navigation.NewItem("Search Console").
		URLFunc(func(ctx context.Context, _ *U) (string, error) {
			return "https://search.google.com/search-console/index?resource_id=" + configOf(ctx).SearchConsoleProperty, nil
		}).
		OpenURLInNewTab().
		Icon(schema.IconSearchCheck).
		VisibleFor(p.policy.create)
	if group := p.placement.SidebarGroup(); group.English() != "" {
		searchConsole.Group(group)
	}
	resource.Placement(&p.placement)
	page.Placement(&p.placement)
	panel.
		Resources(resource).
		// Only the application reads its posts' titles, so the list gets
		// their column here.
		ResourcesFunc(func(added halogen.PanelResource[U], additions *halogen.ResourceAdditions[U]) *halogen.ResourceAdditions[U] {
			if added != halogen.PanelResource[U](resource) {
				return additions
			}
			return additions.AddColumn(halogen.NewPanelColumn("post", p.postTitles).Label("Post").Placeholder("Added by an editor").
				ToggleableHiddenByDefault())
		}).
		Pages(page).
		NavigationItems(searchConsole).
		RenderHooks(
			halogen.For[U]().NewRenderHook(schema.RenderHookPageHeaderHeadingAfter, "RedirectsNotice").
				PropsFunc(func(ctx context.Context, _ *U, page halogen.HookPage) (any, error) {
					return p.notice(ctx, page)
				}).
				Resources(p.posts).
				Pages(schema.PageComponentResourcesEdit),
			halogen.For[U]().NewRenderHook(schema.RenderHookSidebarNavEnd, "BrokenLinksNotice").
				PropsFunc(func(ctx context.Context, _ *U, _ halogen.HookPage) (any, error) {
					return p.brokenLinksNotice(ctx)
				}).
				VisibleFor(p.policy.create),
		).
		AuthenticatedRoutes(func(route *routing.Router) {
			route.Get("/redirects/broken-links", p.downloadBrokenLinks).Name(brokenLinksRoute)
		}).
		AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "redirects", bundle, "redirects.js").
			Components("RedirectsNotice", "BrokenLinksNotice").
			Stylesheets("redirects.css").
			Schema(1))
}

// The title of the post that kept each of the redirects whose keys are keys.
func (p *Plugin[U]) postTitles(ctx context.Context, _ string, keys []string, _ *U) (map[string]any, error) {
	var ids []int64
	for _, key := range keys {
		if id, err := strconv.ParseInt(key, 10, 64); err == nil {
			ids = append(ids, id)
		}
	}
	kept, err := model.Query[Redirect]().WhereIn("id", ids).WhereNotNull("post_id").Get(ctx)
	if err != nil || len(kept) == 0 {
		return nil, err
	}
	posts := make([]int64, len(kept))
	for i, redirect := range kept {
		posts[i] = *redirect.PostID
	}
	titles, err := p.links.Titles(ctx, posts)
	if err != nil {
		return nil, err
	}
	values := map[string]any{}
	for _, redirect := range kept {
		if title, ok := titles[*redirect.PostID]; ok {
			values[strconv.FormatInt(redirect.ID, 10)] = title
		}
	}

	return values, nil
}

// Boot refuses to start with a post path under the path of a panel that
// adds the plugin, on the website's host, where the panel answers rather
// than the website, which would keep every rename's old link as a redirect
// into the panel.
func (p *Plugin[U]) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	if panel.Domain != "" {
		return nil
	}
	if path := configFrom(app.Env()).PostPath; strings.HasPrefix(path, strings.TrimSuffix(panel.Path, "/")+"/") {
		return fmt.Errorf("REDIRECTS_POST_PATH %q is under the panel's path %q, where the panel answers rather than the website: choose a path outside it, such as /read/", path, panel.Path)
	}

	return nil
}

func configFrom(env *config.Env) *Config {
	return &Config{
		PostPath:              env.String("REDIRECTS_POST_PATH", "/read/"),
		SearchConsoleProperty: env.String("REDIRECTS_SEARCH_CONSOLE_PROPERTY", "https://theforge.example/"),
	}
}

// NoticeProps is what RedirectsNotice, the banner under the heading of a
// post's edit page, receives as props, which
// resources/js/halogen/redirects-notice.schema.json describes.
type NoticeProps struct {
	// PostPath is where the website serves a post, before its ending.
	PostPath string `json:"postPath"`
	// OldLinks are the old links of the post whose edit page it heads,
	// oldest first, which still lead to it.
	OldLinks []string `json:"oldLinks"`
	// Kept says that a renamed post keeps its old links, in the user's
	// language, with :path for PostPath.
	Kept string `json:"kept"`
	// OldLinksLead says that the post's old links lead to it, in the user's
	// language, with :links for OldLinks.
	OldLinksLead string `json:"oldLinksLead"`
}

// Read once the page read the post under its policy.
func (p *Plugin[U]) notice(ctx context.Context, page halogen.HookPage) (NoticeProps, error) {
	props := NoticeProps{
		PostPath:     configOf(ctx).PostPath,
		OldLinks:     []string{},
		Kept:         lang.Get(ctx, "Renamed posts keep their old :path links."),
		OldLinksLead: lang.Get(ctx, "This post's old links lead here: :links."),
	}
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

// A rename changes the slug. It runs in the save's transaction.
func (p *Plugin[U]) keepOldPostLink(ctx context.Context, posts string, e halogen.RecordUpdated) error {
	if e.Resource != posts {
		return nil
	}
	change, ok := e.Change(p.links.TitleField())
	if !ok {
		return nil
	}
	var old, title string
	postID := keyOf(e.Key)
	if postID == nil || json.Unmarshal(change.Old, &old) != nil || json.Unmarshal(change.New, &title) != nil {
		return nil
	}
	from, err := p.postLink(ctx, *postID, old)
	if err != nil {
		return err
	}
	to, err := p.postLink(ctx, *postID, title)
	if err != nil || from == to {
		return err
	}

	return keep(ctx, postID, from, to)
}

// It runs in the save's transaction.
func (p *Plugin[U]) reserveOldLinks(ctx context.Context, posts string, e halogen.RecordCreated) error {
	if e.Resource != posts {
		return nil
	}
	change, ok := e.Change(p.links.TitleField())
	if !ok {
		return nil
	}
	var title string
	postID := keyOf(e.Key)
	if postID == nil || json.Unmarshal(change.New, &title) != nil {
		return nil
	}
	link, err := p.postLink(ctx, *postID, title)
	if err != nil {
		return err
	}

	return claim(ctx, postID, link)
}

func (p *Plugin[U]) postLink(ctx context.Context, postID int64, title string) (string, error) {
	ending, err := p.links.LinkEnding(ctx, postID, title)

	return configOf(ctx).PostPath + ending, err
}

// A reader takes one redirect: the links that led to from lead to to directly, and to, a live link again, leads nowhere.
// An editor's redirect of from stays as the editor set it.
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

// The post's own old link stops leading elsewhere. Another post's, or an editor's redirect, refuses the path, since its
// readers would land on this post and only an editor changes where a link leads.
func claim(ctx context.Context, postID *int64, path string) error {
	redirect, err := model.Query[Redirect]().WhereEq("from_path", path).First(ctx)
	switch {
	case db.IsNotFound(err):
		return nil
	case err != nil:
		return err
	case redirect.PostID == nil || postID == nil || *redirect.PostID != *postID:
		return web.Errorf(http.StatusConflict, "%s", lang.Get(ctx, "The address \":path\" is an old link that leads to :to. Choose another title.", "path", path, "to", redirect.ToPath))
	}
	_, err = model.Query[Redirect]().WhereEq("id", redirect.ID).Delete(ctx)

	return err
}

// Nil for a key that isn't an integer.
func keyOf(key any) *int64 {
	switch key := key.(type) {
	case int64:
		return &key
	case int:
		return new(int64(key))
	}

	return nil
}
