package redirects_test

import (
	"cmp"
	"context"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	haloschema "halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	redirects "github.com/halogenhq/halogen-redirects/go"
)

// The editor, 1, manages the redirects, the viewer, 2, sees them, and the
// writer, 3, has nothing to do with them.
type user struct{ ID int64 }

func (u user) AuthIdentifier() string   { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string       { return "" }
func (user) AuthRememberToken() string  { return "" }
func (u user) CanManageRedirects() bool { return u.ID == 1 }
func (u user) CanViewRedirects() bool   { return u.ID <= 2 }

func (user) Tenants(ctx context.Context) ([]website, error) {
	return model.Query[website]().Get(ctx)
}

func (user) CanAccessTenant(context.Context, *website) (bool, error) { return true, nil }

var editor, viewer, writer = &user{ID: 1}, &user{ID: 2}, &user{ID: 3}

type website struct {
	ID   int64  `json:"id"`
	Slug string `json:"slug"`
}

func (website) RouteKeyName() string { return "slug" }
func (w website) TenantName() string { return w.Slug }

type post struct {
	model.Model

	ID        int64     `json:"id"`
	Title     string    `json:"title"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

func (post) LinkColumn() string { return "slug" }

func (post) Link(_ context.Context, slug string) (string, error) {
	if strings.HasPrefix(slug, "draft-") {
		return "", nil
	}
	// As a route's own URL may be.
	if strings.HasPrefix(slug, "full-") {
		return "https://website.example/posts/" + slug + "/", nil
	}

	return "/posts/" + slug, nil
}

func everyone[U auth.Authenticatable]() auth.Ability[U] {
	return func(context.Context, *U) error { return nil }
}

func posts() *halogen.Resource[post, user] {
	each := func(*post) auth.Ability[user] { return everyone[user]() }

	return halogen.For[user]().NewResource[post]().
		WithoutTenantScope().
		Policy(halogen.Policy[post, user]{ViewAny: everyone[user], Create: everyone[user], Update: each, Delete: each}).
		RecordTitleAttribute(func(p *post) *string { return &p.Title }).
		Form(func(p *post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required(), form.NewTextInput(&p.Slug).Required())
		}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func panel(plugin *redirects.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone[user]).Renderer(react.New()).Resources(posts()).Plugins(plugin)
}

func plugin() *redirects.Plugin[user] {
	return redirects.New[user]().Owner[post]().ExternalOrigins("https://shop.example").MissingPages()
}

func options(panels ...laravel.Package) laravel.Options {
	return laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: panels,
		Migrations: []db.Migration{{Name: "2026_12_31_000000_create_posts_table", Run: func(ctx context.Context) error {
			return schema.Create(ctx, "posts", func(table *schema.Blueprint) {
				table.ID()
				table.String("title")
				table.String("slug")
				table.Timestamps()
			})
		}}},
	}
}

// On SQLite in memory, or the PostgreSQL, MySQL or MariaDB database that
// DATABASE_URL names.
func newApp(t *testing.T, plugin *redirects.Plugin[user]) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, options(panel(plugin), console.New[user]()),
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func newPost(t *testing.T, client *laraveltest.Client, slug string) post {
	t.Helper()
	p := post{Title: "A post", Slug: slug}
	if err := model.Create(client.Context(), &p); err != nil {
		t.Fatal(err)
	}

	return p
}

func rename(t *testing.T, client *laraveltest.Client, p *post, slug string) {
	t.Helper()
	if err := model.Update(client.Context(), p, db.Values{"slug": slug}); err != nil {
		t.Fatal(err)
	}
}

func redirect(t *testing.T, client *laraveltest.Client, from, to string) redirects.Redirect {
	t.Helper()
	r := redirects.Redirect{FromPath: from, ToPath: to}
	if err := model.Create(client.Context(), &r); err != nil {
		t.Fatal(err)
	}

	return r
}

func missingPage(t *testing.T, client *laraveltest.Client, path string) redirects.MissingPage {
	t.Helper()
	page := redirects.MissingPage{Path: path, Hits: 1, FirstSeenAt: client.Now(), LastSeenAt: client.Now()}
	if err := model.Create(client.Context(), &page); err != nil {
		t.Fatal(err)
	}

	return page
}

// The old addresses and where each leads, oldest first.
func assertRedirects(t *testing.T, client *laraveltest.Client, want ...string) {
	t.Helper()
	rows, err := model.Query[redirects.Redirect]().OrderBy("id").Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	got := make([]string, len(rows))
	for i, row := range rows {
		got[i] = row.FromPath + " > " + row.ToPath
	}
	if !slices.Equal(got, want) {
		t.Errorf("the redirects are %q, want %q", got, want)
	}
}

func assertMissing(t *testing.T, client *laraveltest.Client, want ...string) {
	t.Helper()
	paths, err := model.Query[redirects.MissingPage]().Pluck[string](client.Context(), "path")
	if err != nil {
		t.Fatal(err)
	}
	slices.Sort(paths)
	if !slices.Equal(paths, want) {
		t.Errorf("the missing pages are %q, want %q", paths, want)
	}
}

func page(id int64) string { return "/admin/missing-pages/" + strconv.FormatInt(id, 10) }

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(redirects.New[user]()), "redirects", schemas)
	halogentest.AssertPluginConforms(t, panel(plugin().IgnoredPaths("/feed/*").Cluster(halogen.NewCluster("Website"))), "redirects", schemas)
	// What the plugin directory's check of a release boots.
	checked := halogen.NewPanel("admin", everyone[redirects.CheckUser]).Renderer(react.New()).Plugins(redirects.New[redirects.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "redirects", schemas)
}

func TestEveryOldAddressLeadsStraightToTheLatest(t *testing.T) {
	client := newApp(t, plugin())
	p := newPost(t, client, "first")
	rename(t, client, &p, "second")
	rename(t, client, &p, "third")
	assertRedirects(t, client, "/posts/first > /posts/third", "/posts/second > /posts/third")
	client.AssertDatabaseHas("halogen_redirects", db.Values{"owner_type": "post", "owner_id": strconv.FormatInt(p.ID, 10), "status": "permanent"})

	// Its first address is its page again.
	rename(t, client, &p, "first")
	assertRedirects(t, client, "/posts/second > /posts/first", "/posts/third > /posts/first")
	if kept, err := redirects.Of(client.Context(), &p); err != nil || len(kept) != 2 {
		t.Errorf("the post keeps %v: %v", kept, err)
	}
}

func TestAWholeURLOfAPageCountsFromItsPathOn(t *testing.T) {
	client := newApp(t, plugin())
	p := newPost(t, client, "full-first")
	rename(t, client, &p, "full-second")
	rename(t, client, &p, "full-third")
	assertRedirects(t, client, "/posts/full-first > /posts/full-third/", "/posts/full-second > /posts/full-third/")
}

func TestASaveThatKeepsTheAddressAndADraftKeepNothing(t *testing.T) {
	client := newApp(t, plugin())
	kept, draft := newPost(t, client, "kept"), newPost(t, client, "draft-one")
	if err := model.Update(client.Context(), &kept, db.Values{"title": "Another title"}); err != nil {
		t.Fatal(err)
	}
	rename(t, client, &draft, "published")
	assertRedirects(t, client)
}

func TestARedirectThatSomebodyAddedStaysThroughARename(t *testing.T) {
	client := newApp(t, plugin())
	p := newPost(t, client, "sale")
	redirect(t, client, "/posts/sale", "/offers")
	redirect(t, client, "/promo", "/posts/sale")
	rename(t, client, &p, "winter-sale")
	assertRedirects(t, client, "/posts/sale > /offers", "/promo > /posts/winter-sale")
}

func TestADeletedPostsOldAddressesAreForgotten(t *testing.T) {
	client := newApp(t, plugin())
	p := newPost(t, client, "first")
	rename(t, client, &p, "second")
	redirect(t, client, "/promo", "/posts/second")
	if err := model.Delete(client.Context(), &p); err != nil {
		t.Fatal(err)
	}
	assertRedirects(t, client, "/promo > /posts/second")
}

func TestAnOldAddressIsAnsweredAndCounted(t *testing.T) {
	client := newApp(t, plugin())
	visitor := client.WithoutRedirects()
	about := redirect(t, client, "/about-us", "/about?tab=team#top")
	sale := redirects.Redirect{FromPath: "/bài cũ", ToPath: "https://shop.example/sale", Status: redirects.StatusTemporary}
	if err := model.Create(client.Context(), &sale); err != nil {
		t.Fatal(err)
	}

	visitor.Get("/about-us/?utm_source=mail").AssertStatus(301).
		AssertHeader("Location", "/about?tab=team&utm_source=mail#top").
		AssertHeader("Cache-Control", "no-cache")
	visitor.Get("/b%C3%A0i%20c%C5%A9").AssertStatus(302).AssertHeader("Location", "https://shop.example/sale")
	visitor.PostJSON("/about-us", nil).AssertNotFound()

	client.AssertDatabaseHas("halogen_redirects", db.Values{"id": about.ID, "hits": 1})
	counted := client.Find[redirects.Redirect](sale.ID)
	if counted.Hits != 1 || counted.LastHitAt == nil {
		t.Errorf("the redirect counted %d visits, the last at %v", counted.Hits, counted.LastHitAt)
	}
	if !counted.UpdatedAt.Equal(sale.UpdatedAt) {
		t.Error("a visit counts as an edit")
	}
}

func TestASectionMovesWithWhatIsUnderIt(t *testing.T) {
	client := newApp(t, plugin())
	redirect(t, client, "/blog/*", "/news/*")
	redirect(t, client, "/blog/2020/*", "/archive")
	redirect(t, client, "/blog/rust", "/rust")
	visitor := client.WithoutRedirects()
	for path, location := range map[string]string{
		"/blog":               "/news",
		"/blog/go/generics":   "/news/go/generics",
		"/blog/2020/may":      "/archive",
		"/blog/rust":          "/rust",
		"/blog//evil.example": "/news/evil.example",
	} {
		visitor.Get(path).AssertStatus(301).AssertHeader("Location", location)
	}
	visitor.Get("/blogger").AssertNotFound()
}

func TestASectionMayLeadToAPageInsideItself(t *testing.T) {
	client := newApp(t, plugin())
	for from, to := range map[string]string{"/blog/*": "/blog", "/events/*": "/events/archive"} {
		client.ActingAs(editor).WithoutRedirects().PostJSON("/admin/redirects", map[string]any{"from_path": from, "to_path": to, "status": "permanent"}).AssertFound()
	}
	visitor := client.WithoutRedirects()
	visitor.Get("/blog/2026/rust").AssertStatus(301).AssertHeader("Location", "/blog")
	visitor.Get("/events/may").AssertStatus(301).AssertHeader("Location", "/events/archive")
	// The website has no page there, so nothing ends the circle.
	visitor.Get("/blog").AssertNotFound()
}

func TestACircleAndThePanelsOwnAddressesStayMissing(t *testing.T) {
	client := newApp(t, plugin())
	redirect(t, client, "/there", "/back")
	redirect(t, client, "/back", "/there")
	redirect(t, client, "/admin/old", "/about")
	redirect(t, client, "/elsewhere", "https://evil.example")
	for _, path := range []string{"/there", "/admin/old", "/elsewhere"} {
		client.WithoutRedirects().Get(path).AssertNotFound()
	}
	client.AssertDatabaseMissing("halogen_missing_pages", db.Values{"path": "/admin/old"})
}

func TestWhoManagesTheRedirectsWritesThemAndWhoSeesThemReadsThem(t *testing.T) {
	client := newApp(t, plugin())
	row := redirect(t, client, "/rss", "/feed")
	for _, reader := range []*user{editor, viewer} {
		halogentest.ReadList(t, client.ActingAs(reader).Get("/admin/redirects").AssertOK()).AssertCanSeeTableRecords(row.ID)
	}
	client.ActingAs(writer).Get("/admin/redirects").AssertForbidden()

	sponsors := map[string]any{"from_path": "https://website.example/sponsors/?ref=footer", "to_path": "/partners", "status": "temporary"}
	client.ActingAs(viewer).WithoutRedirects().PostJSON("/admin/redirects", sponsors)
	client.AssertDatabaseMissing("halogen_redirects", db.Values{"from_path": "/sponsors"})
	client.ActingAs(editor).WithoutRedirects().PostJSON("/admin/redirects", sponsors).AssertFound()
	client.AssertDatabaseHas("halogen_redirects", db.Values{"from_path": "/sponsors", "to_path": "/partners", "status": "temporary", "owner_type": nil})
}

func TestTheFormRefusesWhatTheWebsiteCantAnswerWith(t *testing.T) {
	client := newApp(t, plugin())
	redirect(t, client, "/b", "/a")
	for _, refused := range []struct{ from, to, field string }{
		{"/blog*", "/news", "from_path"},
		{"/*/blog", "/news", "from_path"},
		{"/b", "/news", "from_path"},
		{"/offer", "offer", "to_path"},
		{"/offer", "//evil.example", "to_path"},
		{"/offer", "https://evil.example", "to_path"},
		{"/offer", "https://shop.example.evil.example", "to_path"},
		{"/offer", "/offers/*", "to_path"},
		{"/offer", "/offer?again=1", "to_path"},
		{"/a", "/b", "to_path"},
		{"/blog/*", "/blog/news/*", "to_path"},
	} {
		client.ActingAs(editor).PostJSON("/admin/redirects", map[string]any{"from_path": refused.from, "to_path": refused.to, "status": "permanent"}).
			AssertInvalid(refused.field)
	}
	assertRedirects(t, client, "/b > /a")
}

func TestASavedRedirectShortensThoseThatLeadToIt(t *testing.T) {
	client := newApp(t, plugin())
	redirect(t, client, "/a", "/b")
	client.ActingAs(editor).WithoutRedirects().PostJSON("/admin/redirects", map[string]any{"from_path": "/b", "to_path": "/c", "status": "permanent"}).AssertFound()
	assertRedirects(t, client, "/a > /c", "/b > /c")
}

func TestTheListNamesTheRecordThatKeptEachAddress(t *testing.T) {
	client := newApp(t, plugin())
	p := newPost(t, client, "first")
	rename(t, client, &p, "second")
	redirect(t, client, "/rss", "/feed")

	list := client.ActingAs(viewer).Get("/admin/redirects").AssertOK()
	records := map[any]any{}
	for _, row := range list.Prop[[]map[string]any]("records.data") {
		records[row["from_path"]] = row["record"]
	}
	if len(records) != 2 || records["/posts/first"] != "A post" || records["/rss"] != nil {
		t.Errorf("the redirects' records are %v", records)
	}
}

func TestAPastedLinkSaysWhereItLeads(t *testing.T) {
	client := newApp(t, plugin())
	redirect(t, client, "/old", "/new")
	reader := client.ActingAs(viewer).From("/admin/redirects").Client
	leads := halogentest.CallResourceAction(reader, "/admin/redirects", "check-link", map[string]any{"link": "https://website.example/old?utm_source=mail"})
	halogentest.AssertNotified(t, leads, haloschema.StatusSuccess, "/old leads to /new, with a 301")
	nowhere := halogentest.CallResourceAction(reader, "/admin/redirects", "check-link", map[string]any{"link": "/nowhere"})
	halogentest.AssertNotified(t, nowhere, haloschema.StatusInfo, "/nowhere has no redirect")
}

func TestTheMissingPagesAreOffByDefault(t *testing.T) {
	client := newApp(t, redirects.New[user]())
	client.Get("/nowhere").AssertNotFound()
	client.AssertDatabaseCount("halogen_missing_pages", 0)
	client.ActingAs(editor).Get("/admin/missing-pages").AssertNotFound()
}

func TestAMissingPageIsKeptWithThePageThatLinksToIt(t *testing.T) {
	client := newApp(t, plugin())
	client.WithHeader("Referer", "https://elsewhere.example/links?session=1").Get("/nowhere").AssertNotFound()
	client.AssertDatabaseHas("halogen_missing_pages", db.Values{
		"path": "/nowhere", "hits": 1, "linked_from": "https://elsewhere.example/links", "has_own_link": false,
	})
	client.WithHeader("Referer", "http://example.com/about?tab=team").Get("/nowhere?page=2").AssertNotFound()
	client.AssertDatabaseHas("halogen_missing_pages", db.Values{"path": "/nowhere", "hits": 2, "linked_from": "/about", "has_own_link": true})

	for _, path := range []string{"/wp-login.php", "/.env", "/api/posts", "/posts/*"} {
		client.Get(path).AssertNotFound()
	}
	assertMissing(t, client, "/nowhere")
}

func TestAMinuteKeepsTenMissingPages(t *testing.T) {
	client := newApp(t, plugin())
	for i := range 12 {
		client.Get(fmt.Sprintf("/nowhere-%d", i)).AssertNotFound()
	}
	client.AssertDatabaseCount("halogen_missing_pages", 10)
	client.Travel(61 * time.Second)
	client.Get("/nowhere-12").AssertNotFound()
	client.AssertDatabaseCount("halogen_missing_pages", 11)
}

func TestAFullTableLosesThePageThatWasAskedForLeast(t *testing.T) {
	client := newApp(t, plugin())
	pages := make([]db.Values, 10_000)
	for i := range pages {
		pages[i] = db.Values{"path": fmt.Sprintf("/wanted-%d", i), "hits": 2, "has_own_link": false, "first_seen_at": client.Now(), "last_seen_at": client.Now()}
	}
	pages[0]["path"], pages[0]["hits"], pages[0]["has_own_link"] = "/linked", 1, true
	pages[1]["path"], pages[1]["hits"] = "/rare", 1
	for some := range slices.Chunk(pages, 500) {
		if err := db.Table("halogen_missing_pages").Insert(client.Context(), some...); err != nil {
			t.Fatal(err)
		}
	}

	client.Get("/nowhere").AssertNotFound()
	client.AssertDatabaseCount("halogen_missing_pages", 10_000).
		AssertDatabaseMissing("halogen_missing_pages", db.Values{"path": "/rare"}).
		AssertDatabaseHas("halogen_missing_pages", db.Values{"path": "/linked"}).
		AssertDatabaseHas("halogen_missing_pages", db.Values{"path": "/nowhere"})

	if _, err := model.Query[redirects.MissingPage]().Update(client.Context(), db.Values{"ignored_at": client.Now()}); err != nil {
		t.Fatal(err)
	}
	client.Get("/one-too-many").AssertNotFound()
	client.AssertDatabaseCount("halogen_missing_pages", 10_000).
		AssertDatabaseMissing("halogen_missing_pages", db.Values{"path": "/one-too-many"})
}

func TestAMissingPageIsAnsweredOrIgnored(t *testing.T) {
	client := newApp(t, plugin())
	wanted, scanned := missingPage(t, client, "/wanted"), missingPage(t, client, "/scanned")
	lead := func(user *user, to string) {
		halogentest.CallAction(client.ActingAs(user).WithoutRedirects().Client, page(wanted.ID), "add-redirect", map[string]any{"to_path": to, "status": "permanent"})
	}
	lead(editor, "/wanted")
	lead(viewer, "/found")
	assertRedirects(t, client)
	lead(editor, "/found")
	assertRedirects(t, client, "/wanted > /found")
	assertMissing(t, client, "/scanned")

	halogentest.CallAction(client.ActingAs(editor).WithoutRedirects().Client, page(scanned.ID), "ignore-page", nil).AssertFound()
	if client.Find[redirects.MissingPage](scanned.ID).IgnoredAt == nil {
		t.Error("the page isn't ignored")
	}
	halogentest.CallAction(client.ActingAs(editor).WithoutRedirects().Client, page(scanned.ID), "show-page-again", nil).AssertFound()
	if client.Find[redirects.MissingPage](scanned.ID).IgnoredAt != nil {
		t.Error("the page stays ignored")
	}
}

func TestTheSelectedMissingPagesLeadToOneAddress(t *testing.T) {
	client := newApp(t, plugin())
	first, second := missingPage(t, client, "/first"), missingPage(t, client, "/second")
	halogentest.CallBulkAction(client.ActingAs(editor).WithoutRedirects().Client, "/admin/missing-pages", "add-redirects",
		[]any{first.ID, second.ID}, map[string]any{"to_path": "/found", "status": "temporary"}).AssertFound()
	client.AssertDatabaseHas("halogen_redirects", db.Values{"from_path": "/first", "to_path": "/found", "status": "temporary"}).
		AssertDatabaseHas("halogen_redirects", db.Values{"from_path": "/second", "to_path": "/found"})
	assertMissing(t, client)
}

func TestASectionAnswersTheMissingPagesUnderIt(t *testing.T) {
	client := newApp(t, plugin())
	for _, path := range []string{"/blog/rust", "/blog", "/blogger", "/Blog/rust"} {
		missingPage(t, client, path)
	}
	client.ActingAs(editor).WithoutRedirects().PostJSON("/admin/redirects", map[string]any{"from_path": "/blog/*", "to_path": "/news", "status": "permanent"}).AssertFound()
	assertMissing(t, client, "/Blog/rust", "/blogger")
}

func TestThePruneForgetsWhatNobodyAskedForInAMonth(t *testing.T) {
	client := newApp(t, plugin())
	missingPage(t, client, "/stale")
	ignored := missingPage(t, client, "/ignored")
	if err := model.Update(client.Context(), &ignored, db.Values{"ignored_at": client.Now()}); err != nil {
		t.Fatal(err)
	}
	client.Travel(31 * 24 * time.Hour)
	missingPage(t, client, "/fresh")
	client.Command("halogen:prune").AssertSuccessful()
	assertMissing(t, client, "/fresh", "/ignored")
}

func TestASharedListAndAnotherWebsiteTakeAWord(t *testing.T) {
	start := func(plugin *redirects.Plugin[user]) error {
		app := options(halogen.NewPanel("admin", everyone[user]).Renderer(react.New()).Tenant[website]().Resources(posts()).Plugins(plugin))
		app.Env = config.NewEnv(map[string]string{"DATABASE_URL": "sqlite::memory:"})
		_, err := laravel.New(app)

		return err
	}
	for want, plugin := range map[string]*redirects.Plugin[user]{
		"AcrossTenants": redirects.New[user](),
		`its ExternalOrigins names "shop.example"`: redirects.New[user]().AcrossTenants().ExternalOrigins("shop.example"),
	} {
		if err := start(plugin); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the panel starts with %v, want %q", err, want)
		}
	}
	if err := start(redirects.New[user]().AcrossTenants().ExternalOrigins("https://shop.example")); err != nil {
		t.Errorf("the panel doesn't start: %v", err)
	}
}

func TestTwoPanelsShareTheSettings(t *testing.T) {
	start := func(plugin *redirects.Plugin[user]) error {
		editors := halogen.NewPanel("editors", everyone[user]).Renderer(react.New()).Resources(posts()).Plugins(plugin)
		app := options(panel(redirects.New[user]().Owner[post]()), editors)
		app.Env = config.NewEnv(map[string]string{"DATABASE_URL": "sqlite::memory:"})
		_, err := laravel.New(app)

		return err
	}
	for name, plugin := range map[string]*redirects.Plugin[user]{"owners": redirects.New[user](), "missing pages": redirects.New[user]().Owner[post]().MissingPages()} {
		if err := start(plugin); err == nil || !strings.Contains(err.Error(), "another panel adds the plugin with other settings") {
			t.Errorf("with other %s, the application starts with %v", name, err)
		}
	}
	if err := start(redirects.New[user]().Owner[post]().NavigationGroup("Website")); err != nil {
		t.Errorf("the application doesn't start: %v", err)
	}
}

func TestALinkIsLookedUpByItsPath(t *testing.T) {
	for link, want := range map[string]string{
		" https://website.example/posts/a-headline/?utm_source=mail#comments ": "/posts/a-headline",
		"/posts/a-headline":                        "/posts/a-headline",
		"posts/a-headline":                         "/posts/a-headline",
		"https://website.example/b%C3%A0i-c%C5%A9": "/bài-cũ",
		"/share?url=https://example.com/a":         "/share",
		"/%00":                                     "/%00",
		"https://website.example":                  "/",
		"/":                                        "/",
	} {
		if got := redirects.PathOf(link); got != want {
			t.Errorf("PathOf(%q) is %q, want %q", link, got, want)
		}
	}
}

func TestThePluginBringsItsVietnamese(t *testing.T) {
	ctx := lang.WithLocale(newApp(t, plugin()).Context(), "vi")
	if label := lang.Get(ctx, "Missing pages"); label != "Trang không tồn tại" {
		t.Errorf("the label is %q", label)
	}
}
