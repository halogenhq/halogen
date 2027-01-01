package redirects_test

import (
	"cmp"
	"context"
	"os"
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
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	haloschema "halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"redirects"
)

// The editor, 1, keeps the links, the viewer, 2, reads them, and the writer, 3, has no need of them.
type user struct{ ID int64 }

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }
func (u user) CanKeepLinks() bool      { return u.ID == 1 }
func (u user) CanReadLinks() bool      { return u.ID <= 2 }

var editor, viewer, writer = &user{ID: 1}, &user{ID: 2}, &user{ID: 3}

type post struct {
	model.Model

	ID        int64     `json:"id"`
	Title     string    `json:"title"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

type links struct{}

func (links) TitleField() string { return "title" }
func (links) LinkEnding(_ context.Context, _ int64, title string) (string, error) {
	return str.Slug(title), nil
}
func (links) LinkEndings(ctx context.Context) ([]string, error) {
	return model.Query[post]().Pluck[string](ctx, "slug")
}

func (links) Titles(ctx context.Context, ids []int64) (map[int64]string, error) {
	posts, err := model.Query[post]().WhereIn("id", ids).Get(ctx)
	titles := map[int64]string{}
	for _, p := range posts {
		titles[p.ID] = p.Title
	}

	return titles, err
}

func posts() *halogen.Resource[post, user] {
	allow := func() auth.Ability[user] { return func(context.Context, *user) error { return nil } }
	each := func(*post) auth.Ability[user] { return allow() }

	return halogen.For[user]().NewResource[post]().
		Policy(halogen.Policy[post, user]{ViewAny: allow, Create: allow, Update: each, Delete: each}).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func panel() *halogen.Panel[user] {
	posts := posts()

	// A host's writes commit with their events, so the plugin's refusal of
	// a title rolls the save back.
	return halogen.NewPanel("admin", func() auth.Ability[user] { return func(context.Context, *user) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		DatabaseTransactions().
		Resources(posts).
		Plugins(redirects.New[user](posts, links{}))
}

// The host's foreign key to the plugin's table comes after the plugin's migration.
var fixtures = []db.Migration{
	{Name: "0001_01_01_000000_create_posts_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "posts", func(table *schema.Blueprint) {
			table.ID()
			table.String("title")
			table.String("slug")
			table.Timestamps()
		})
	}},
	{Name: "0001_01_01_000018_constrain_redirects_to_posts", Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "redirects", func(table *schema.Blueprint) {
			table.Foreign("post_id").References("posts", "id").CascadeOnDelete()
		})
	}},
}

// SQLite in memory, or the PostgreSQL, MySQL or MariaDB database that DATABASE_URL names.
func options() laravel.Options {
	return laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Migrations: fixtures,
		Packages:   []laravel.Package{panel()},
	}
}

func newApp(t *testing.T, env map[string]string) *laraveltest.Client {
	t.Helper()
	vars := map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:"), "REDIRECTS_POST_PATH": "/posts/"}
	for name, value := range env {
		vars[name] = value
	}

	return laraveltest.New(t, options(), laraveltest.Env(vars), laraveltest.RefreshDatabase)
}

func create(t *testing.T, client *laraveltest.Client, title string) post {
	t.Helper()
	p := post{Title: title, Slug: str.Slug(title)}
	if err := model.Create(client.Context(), &p); err != nil {
		t.Fatal(err)
	}

	return p
}

// As the writer, through the posts' edit page.
func rename(t *testing.T, client *laraveltest.Client, p post, title string) {
	t.Helper()
	client.ActingAs(writer).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/posts/"+strconv.FormatInt(p.ID, 10), map[string]any{"title": title}).AssertFound()
}

func TestThePluginConformsBesideTheHostsPosts(t *testing.T) {
	halogentest.AssertPluginConforms(t, panel(), "redirects", os.DirFS("resources/js/halogen"))
}

func TestARenamedPostKeepsItsOldLink(t *testing.T) {
	client := newApp(t, nil)
	p := create(t, client, "Rust in 2026")
	rename(t, client, p, "Rust in 2027")

	client.AssertDatabaseHas("redirects", db.Values{
		"post_id": p.ID, "from_path": "/posts/rust-in-2026", "to_path": "/posts/rust-in-2027", "status": "moved_permanently",
	})
}

func TestEarlierLinksLeadStraightToTheCurrentOneAndAPostsOwnLinkIsFreed(t *testing.T) {
	client := newApp(t, nil)
	p := create(t, client, "First take")
	rename(t, client, p, "Second take")
	rename(t, client, p, "Third take")
	client.AssertDatabaseHas("redirects", db.Values{"from_path": "/posts/first-take", "to_path": "/posts/third-take"}).
		AssertDatabaseHas("redirects", db.Values{"from_path": "/posts/second-take", "to_path": "/posts/third-take"})

	rename(t, client, p, "First take")
	client.AssertDatabaseMissing("redirects", db.Values{"from_path": "/posts/first-take"}).
		AssertDatabaseHas("redirects", db.Values{"from_path": "/posts/third-take", "to_path": "/posts/first-take"})
}

func TestAnotherPostsOldLinkRefusesTheTitleAndKeepsTheSave(t *testing.T) {
	client := newApp(t, nil)
	renamed, other := create(t, client, "Rust in 2026"), create(t, client, "Go in 2026")
	rename(t, client, renamed, "Rust in 2027")

	refused := client.ActingAs(writer).From("/admin/posts").
		WithHeader("If-Match", "*").PatchJSON("/admin/posts/"+strconv.FormatInt(other.ID, 10), map[string]any{"title": "Rust in 2026"}).AssertOK()
	halogentest.AssertNotified(t, refused, haloschema.StatusDanger, `The address "/posts/rust-in-2026" is an old link that leads to /posts/rust-in-2027. Choose another title.`)
	client.AssertDatabaseHas("posts", db.Values{"id": other.ID, "title": "Go in 2026"}).
		AssertDatabaseHas("redirects", db.Values{"from_path": "/posts/rust-in-2026", "post_id": renamed.ID})
	client.ActingAs(writer).WithoutRedirects().PostJSON("/admin/posts", map[string]any{"title": "Rust in 2026"}).AssertFound()
	client.AssertDatabaseCount("posts", 2)
}

func TestTheBannerOfAPostsEditPageListsItsOwnOldLinks(t *testing.T) {
	client := newApp(t, nil)
	renamed, other := create(t, client, "Rust in 2026"), create(t, client, "Go in 2026")
	rename(t, client, renamed, "Rust in 2027")
	rename(t, client, other, "Go in 2027")

	edit := client.ActingAs(writer).Get("/admin/posts/" + strconv.FormatInt(renamed.ID, 10) + "/edit").AssertOK()
	described, err := os.ReadFile("resources/js/halogen/redirects-notice.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	props := halogentest.AssertRenderHookProps(t, edit, "RedirectsNotice", described).(map[string]any)
	if links, ok := props["oldLinks"].([]any); props["postPath"] != "/posts/" || !ok || len(links) != 1 || links[0] != "/posts/rust-in-2026" {
		t.Errorf("the banner's props are %v", props)
	}
	if props["kept"] != "Renamed posts keep their old :path links." || props["oldLinksLead"] != "This post's old links lead here: :links." {
		t.Errorf("the banner's words are %v", props)
	}
}

func TestADeletedPostsOldLinksAreForgottenAndAnEditorsStay(t *testing.T) {
	client := newApp(t, nil)
	p := create(t, client, "First take")
	rename(t, client, p, "Second take")
	if err := model.Create(client.Context(), &redirects.Redirect{FromPath: "/take", ToPath: "/posts/second-take", Status: redirects.StatusMovedPermanently}); err != nil {
		t.Fatal(err)
	}

	halogentest.CallAction(client.ActingAs(writer).WithoutRedirects().Client, "/admin/posts/"+strconv.FormatInt(p.ID, 10), "delete", nil).AssertFound()

	client.AssertDatabaseMissing("redirects", db.Values{"post_id": p.ID}).
		AssertDatabaseHas("redirects", db.Values{"from_path": "/take", "post_id": nil})
}

func TestTheUsersWhoKeepTheLinksManageThemAndReadersReadThem(t *testing.T) {
	client := newApp(t, nil)
	feed := redirects.Redirect{FromPath: "/rss", ToPath: "/feed"}
	if err := model.Create(client.Context(), &feed); err != nil {
		t.Fatal(err)
	}

	for _, reader := range []*user{editor, viewer} {
		list := client.ActingAs(reader).Get("/admin/redirects").AssertOK()
		halogentest.ReadList(t, list).AssertCanSeeTableRecords(feed.ID)
	}
	client.ActingAs(writer).Get("/admin/redirects").AssertForbidden()

	client.ActingAs(editor).WithoutRedirects().PostJSON("/admin/redirects", map[string]any{
		"from_path": "https://theforge.example/about-us/?ref=footer", "to_path": "/about", "status": "permanent_redirect",
	}).AssertFound()
	client.AssertDatabaseHas("redirects", db.Values{"from_path": "/about-us", "to_path": "/about", "status": "permanent_redirect"})
	client.ActingAs(viewer).WithoutRedirects().PostJSON("/admin/redirects", map[string]any{"from_path": "/sponsors", "to_path": "/about"})
	client.AssertDatabaseMissing("redirects", db.Values{"from_path": "/sponsors"})
}

func TestTheListNamesThePostThatKeptEachLink(t *testing.T) {
	client := newApp(t, nil)
	rename(t, client, create(t, client, "Rust in 2026"), "Rust in 2027")
	if err := model.Create(client.Context(), &redirects.Redirect{FromPath: "/rss", ToPath: "/feed"}); err != nil {
		t.Fatal(err)
	}

	list := client.ActingAs(viewer).Get("/admin/redirects").AssertOK()
	posts := map[any]any{}
	for _, row := range list.Prop[[]map[string]any]("records.data") {
		posts[row["from_path"]] = row["post"]
	}
	if len(posts) != 2 || posts["/posts/rust-in-2026"] != "Rust in 2027" || posts["/rss"] != nil {
		t.Errorf("the links' posts are %v", posts)
	}
	columns := list.Prop[[]map[string]any]("resource.table.columns")
	if last := columns[len(columns)-1]; last["name"] != "post" || last["placeholder"] != "Added by an editor" {
		t.Errorf("the list ends with %v", last)
	}
}

func TestTheEditorsDownloadTheRedirectsThatLeadNowhere(t *testing.T) {
	client := newApp(t, nil)
	create(t, client, "Live")
	for _, redirect := range []redirects.Redirect{
		{FromPath: "/posts/alive", ToPath: "/posts/live"},
		{FromPath: "/posts/rust-weekly", ToPath: "/posts/rust-in-2027"},
		{FromPath: "/rss", ToPath: "/feed"},
	} {
		if err := model.Create(client.Context(), &redirect); err != nil {
			t.Fatal(err)
		}
	}

	client.ActingAs(viewer).Get("/admin/redirects/broken-links").AssertForbidden()
	download := client.ActingAs(editor).Get("/admin/redirects/broken-links").AssertOK().
		AssertHeader("Content-Type", "text/csv; charset=utf-8").
		AssertHeader("Content-Disposition", `attachment; filename="broken-links.csv"`)
	if want := "from_path,to_path\n/posts/rust-weekly,/posts/rust-in-2027\n"; download.Body != want {
		t.Errorf("the download is %q, want %q", download.Body, want)
	}
}

func TestTheConfigurationReadsTheEnvironment(t *testing.T) {
	client := newApp(t, map[string]string{"REDIRECTS_POST_PATH": "/articles/"})
	config := laravel.ServicesOf[*redirects.Config](client.Context())
	if config.PostPath != "/articles/" || config.SearchConsoleProperty != "https://theforge.example/" {
		t.Errorf("the configuration is %+v", config)
	}
}

func TestAPostPathThatTheWebsiteCantServeStopsTheStartup(t *testing.T) {
	start := func(postPath string) error {
		app := options()
		app.Env = config.NewEnv(map[string]string{"DATABASE_URL": "sqlite::memory:", "REDIRECTS_POST_PATH": postPath})
		_, err := laravel.New(app)

		return err
	}
	for postPath, want := range map[string]string{
		"/posts":        `REDIRECTS_POST_PATH "/posts" isn't a path that ends before a post's slug`,
		"/posts/?page=": `REDIRECTS_POST_PATH "/posts/?page=" isn't a path that ends before a post's slug`,
		"/admin/posts/": `REDIRECTS_POST_PATH "/admin/posts/" is under the panel's path "/admin"`,
	} {
		if err := start(postPath); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("a post path of %s starts with %v, want %q", postPath, err, want)
		}
	}
	if err := start("/posts/"); err != nil {
		t.Errorf("a path that ends before the slug doesn't start: %v", err)
	}
}

func TestEachPanelThatAddsThePluginChecksThePostPathAgainstItsOwn(t *testing.T) {
	start := func(postPath string) error {
		renderer := halogentest.NewFixtureRenderer()
		allow := func() auth.Ability[user] { return func(context.Context, *user) error { return nil } }
		admin, website := posts(), posts()
		app := options()
		app.Packages = []laravel.Package{
			halogen.NewPanel("admin", allow).Renderer(renderer).Resources(admin).Plugins(redirects.New[user](admin, links{})),
			halogen.NewPanel("website", allow).Renderer(renderer).Resources(website).Plugins(redirects.New[user](website, links{})),
		}
		app.Env = config.NewEnv(map[string]string{"DATABASE_URL": "sqlite::memory:", "REDIRECTS_POST_PATH": postPath})
		_, err := laravel.New(app)

		return err
	}
	// The admin panel's value installs, and the website panel's reads the same setting.
	want := `the website panel's redirects plugin: REDIRECTS_POST_PATH "/website/posts/" is under the panel's path "/website"`
	if err := start("/website/posts/"); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a post path under the second panel's starts with %v, want %q", err, want)
	}
	if err := start("/posts/"); err != nil {
		t.Errorf("a post path outside both panels doesn't start: %v", err)
	}
}

func TestALinkIsCheckedByItsPath(t *testing.T) {
	for link, want := range map[string]string{
		" https://theforge.example/posts/a-headline/?utm_source=mail#comments ": "/posts/a-headline",
		"/posts/a-headline":                         "/posts/a-headline",
		"posts/a-headline":                          "/posts/a-headline",
		"https://theforge.example/b%C3%A0i-c%C5%A9": "/bài-cũ",
		"/share?url=https://example.com/a":          "/share",
		"/%00":                                      "/%00",
		"https://theforge.example":                  "/",
		"/":                                         "/",
	} {
		if got := redirects.PathOf(link); got != want {
			t.Errorf("PathOf(%q) is %q, want %q", link, got, want)
		}
	}
}

func TestCheckALinkSaysWhereItLeads(t *testing.T) {
	client := newApp(t, nil)
	if err := model.Create(client.Context(), &redirects.Redirect{FromPath: "/posts/a-headline", ToPath: "/posts/the-headline", Status: redirects.StatusFound}); err != nil {
		t.Fatal(err)
	}
	reader := client.ActingAs(viewer).From("/admin/check-link")
	reader.Get("/admin/check-link").AssertOK().AssertProp("record.post_links", "/posts/…").AssertProp("record.kept", float64(1)).
		AssertProp("record.link", "").AssertProp("record.answer", "").AssertProp("page.submitLabel", "Check")
	link := "https://theforge.example/posts/a-headline/?utm_source=mail"
	leads := reader.PatchJSON("/admin/check-link", map[string]any{"link": link}).AssertOK()
	halogentest.AssertNotified(t, leads, haloschema.StatusSuccess, "/posts/a-headline leads to /posts/the-headline, with a 302")
	reader.Get("/admin/check-link").AssertProp("record.link", link).
		AssertProp("record.answer", "/posts/a-headline leads to /posts/the-headline, with a 302")
	client.ActingAs(editor).Get("/admin/check-link").AssertProp("record.link", "")
	served := reader.PatchJSON("/admin/check-link", map[string]any{"link": "/about"}).AssertOK()
	halogentest.AssertNotified(t, served, haloschema.StatusInfo, "/about has no redirect")
	reader.PatchJSON("/admin/check-link", map[string]any{"link": ""}).AssertUnprocessable()
	client.ActingAs(writer).PatchJSON("/admin/check-link", map[string]any{"link": "/about"}).AssertForbidden()
}
