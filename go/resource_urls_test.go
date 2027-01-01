package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// markAsShipped and the links page are fixtures: a record action of posts,
// and a page that links to its modal on a post.

type markAsShipped struct{}

func (markAsShipped) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Name("ship")
}

func (markAsShipped) Authorize(context.Context, *staffer, *post) error { return nil }

func (markAsShipped) Handle(context.Context, *post, *staffer, struct{}) (*action.Result, error) {
	return nil, nil
}

type archivePost struct{}

func (archivePost) Authorize(context.Context, *staffer, *post) error { return nil }

// refundPost runs on the post as the user saw it, which no notification names.
type refundPost struct{ markAsShipped }

func (refundPost) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Name("refund").RequiresVersion()
}

type links struct {
	posts *halogen.Resource[post, staffer]
	fresh func() *halogen.Resource[post, staffer]
	filed func() *halogen.Resource[post, staffer]
}

func (links) Component() string                         { return "Links" }
func (links) Slug() string                              { return "links" }
func (links) Title(context.Context) string              { return "Links" }
func (links) Authorize(context.Context, *staffer) error { return nil }

func (l links) Props(ctx context.Context, _ *staffer, _ struct{}) (map[string]string, error) {
	ship, err := l.posts.ActionURL[markAsShipped](ctx, &post{ID: 12})
	if err != nil {
		return nil, err
	}
	run, err := l.posts.RunURL[markAsShipped](ctx, &post{ID: 12})
	if err != nil {
		return nil, err
	}
	_, unplaced := l.posts.RunURL[archivePost](ctx, &post{ID: 12})
	_, versioned := l.posts.RunURL[refundPost](ctx, &post{ID: 12})
	fresh, err := l.fresh().RunURL[markAsShipped](ctx, &post{ID: 12})
	if err != nil {
		return nil, err
	}
	filled, err := l.fresh().CreateURL(ctx, func(data *form.FormData[post]) { data.Set(&data.Record().Title, "Shipped") })
	if err != nil {
		return nil, err
	}
	filed, err := l.filed().ViewURL(ctx, &post{ID: 12})
	if err != nil {
		return nil, err
	}

	return map[string]string{"ship": ship, "run": run, "unplaced": unplaced.Error(), "versioned": versioned.Error(), "fresh": fresh, "filled": filled, "filed": filed}, nil
}

func TestAnActionURLOpensTheActionsModalOnTheRecordInTheList(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	all := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	each := func(*post) auth.Ability[staffer] { return all() }
	// A host's function builds the resource afresh, as Shop's Orders does, so its posts and its archive share their
	// policy by its Owner.
	build := func() *halogen.Resource[post, staffer] {
		return halogen.For[staffer]().NewResource[post]().
			Policy(halogen.Policy[post, staffer]{Owner: "PostPolicy", ViewAny: all, Create: all, Update: each, Delete: each}).
			Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
			RecordActions(action.NewRecordAction(markAsShipped{}), action.NewRecordAction(refundPost{}))
	}
	desk := halogen.NewCluster("Desk")
	// The archive's URLs are under its cluster's path, which a boot gives.
	archive := func() *halogen.Resource[post, staffer] {
		return build().Slug("archive").PluralModelLabel("archived posts").Cluster(desk)
	}
	posts := build()
	panel := halogen.NewPanel("admin", all).Renderer(renderer).Resources(posts, archive()).
		CustomPages(halogen.NewCustomPage(links{posts, build, archive})).
		AssetModules(testModule(renderer).Pages("Links"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })

	editor.Get("/admin/links").AssertOK().
		AssertProp("props.ship", "http://example.com/admin/posts?action=ship&record=12").
		AssertProp("props.run", "http://example.com/admin/posts/12/actions/ship").
		AssertProp("props.unplaced", "halogen: the posts resource has no record action archivePost to run: add it to the resource's record actions").
		AssertProp("props.versioned", "halogen: the refund action requires the version of the record, which a notification's run doesn't name: link to the record's page").
		AssertProp("props.fresh", "http://example.com/admin/posts/12/actions/ship").
		AssertProp("props.filled", "http://example.com/admin/posts/create?fill%5Btitle%5D=Shipped").
		AssertProp("props.filed", "http://example.com/admin/desk/archive/12")
}

func TestACloneIsAResourceOfItsOwnThatMayCreateNothing(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	all := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	each := func(*post) auth.Ability[staffer] { return all() }
	posts := halogen.For[staffer]().NewResource[post]().
		Policy(halogen.Policy[post, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	// The shelf creates nothing, so its form may leave the title out.
	archived := posts.Clone().Slug("archived-posts").PluralModelLabel("archived posts").WithoutCreatePage().
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Disabled()) })
	panel := halogen.NewPanel("admin", all).Renderer(renderer).Resources(posts, archived)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })

	if posts.Labels().Slug != "posts" || archived.Labels().Slug != "archived-posts" {
		t.Errorf("the slugs are %q and %q", posts.Labels().Slug, archived.Labels().Slug)
	}
	editor.Get("/admin/posts/create").AssertOK()
	editor.Get("/admin/archived-posts/create").AssertNotFound()
	editor.PostJSON("/admin/archived-posts", map[string]any{"title": "Shelved"}).AssertNotFound()
}

// Its resource nests under the posts'.
type postNote struct {
	ID     int64  `json:"id"`
	Body   string `json:"body"`
	PostID int64  `json:"post_id"`

	Post *post `json:"post,omitzero" model:"belongs_to"`
}

// It links to a post's notes from outside the post's pages.
type crossLinks struct {
	posts *halogen.Resource[post, staffer]
	notes *halogen.Resource[postNote, staffer]
	desk  *halogen.Page[preferences, staffer]
	write *halogen.Panel[staffer]
}

func (crossLinks) Component() string                         { return "Links" }
func (crossLinks) Slug() string                              { return "links" }
func (crossLinks) Title(context.Context) string              { return "Links" }
func (crossLinks) Authorize(context.Context, *staffer) error { return nil }

func (l crossLinks) Props(ctx context.Context, _ *staffer, _ struct{}) (map[string]string, error) {
	links := map[string]string{}
	for name, link := range map[string]func() (string, error){
		"index":      func() (string, error) { return l.posts.IndexURLIn(ctx, l.write) },
		"create":     func() (string, error) { return l.posts.CreateURLIn(ctx, l.write) },
		"edit":       func() (string, error) { return l.posts.EditURLIn(ctx, l.write, &post{ID: 12}) },
		"view":       func() (string, error) { return l.posts.ViewURLIn(ctx, l.write, &post{ID: 12}) },
		"page":       func() (string, error) { return l.desk.URL(ctx) },
		"pageIn":     func() (string, error) { return l.desk.URLIn(ctx, l.write) },
		"notes":      func() (string, error) { return l.notes.Under(&post{ID: 12}).IndexURL(ctx) },
		"noteIn":     func() (string, error) { return l.notes.Under(&post{ID: 12}).EditURLIn(ctx, l.write, &postNote{ID: 3}) },
		"unnamed":    func() (string, error) { return l.notes.IndexURL(ctx) },
		"notParent":  func() (string, error) { return l.notes.Under(&postNote{ID: 1}).IndexURL(ctx) },
		"notNested":  func() (string, error) { return l.posts.Under(&post{ID: 12}).IndexURL(ctx) },
		"unregister": func() (string, error) { return l.notes.Under(&post{ID: 12}).IndexURLIn(ctx, l.write) },
	} {
		location, err := link()
		if err != nil {
			location = err.Error()
		}
		links[name] = location
	}

	return links, nil
}

func TestURLsInAPanelLinkIntoThePanelTheyName(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	all := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	posts := halogen.For[staffer]().NewResource[post]().
		Policy(halogen.Policy[post, staffer]{ViewAny: all, Create: all, Update: func(*post) auth.Ability[staffer] { return all() }, Delete: func(*post) auth.Ability[staffer] { return all() }}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	notes := halogen.For[staffer]().NewResource[postNote]().
		Policy(halogen.Policy[postNote, staffer]{ViewAny: all, Create: all, Update: func(*postNote) auth.Ability[staffer] { return all() }, Delete: func(*postNote) auth.Ability[staffer] { return all() }}).
		Table(func(n *postNote) *table.Table { return table.New(table.NewTextColumn(&n.Body)) }).
		ParentResource(posts, func(n *postNote) **post { return &n.Post })
	desk := halogen.NewPage[preferences]("Desk", all).Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })
	write := halogen.NewPanel("write", all).Renderer(renderer).Resources(posts).Pages(desk)
	admin := halogen.NewPanel("admin", all).Renderer(renderer).Resources(posts, notes).Pages(desk).
		CustomPages(halogen.NewCustomPage(crossLinks{posts, notes, desk, write})).
		AssetModules(testModule(renderer).Pages("Links"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{admin, write}})
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })

	editor.Get("/admin/links").AssertOK().
		AssertProp("props.index", "http://example.com/write/posts").
		AssertProp("props.create", "http://example.com/write/posts/create").
		AssertProp("props.edit", "http://example.com/write/posts/12/edit").
		AssertProp("props.view", "http://example.com/write/posts/12").
		AssertProp("props.page", "http://example.com/admin/desk").
		AssertProp("props.pageIn", "http://example.com/write/desk").
		AssertProp("props.notes", "http://example.com/admin/posts/12/post-notes").
		AssertProp("props.noteIn", `urls: no route is named "halogen.write.posts.post-notes.edit"`).
		AssertProp("props.unnamed", "halogen: the post-notes resource's URLs are under a record of the posts resource: name it with Under").
		AssertProp("props.notParent", "halogen: the post-notes resource nests under the posts resource, whose records aren't halogen_test.postNote").
		AssertProp("props.notNested", "halogen: the posts resource nests under no resource: drop Under").
		AssertProp("props.unregister", `urls: no route is named "halogen.write.posts.post-notes.index"`)
	if got, err := posts.IndexURLIn(client.Context(), write); err != nil || got != "http://localhost/write/posts" {
		t.Errorf("outside a request, the portal's posts are at %q, %v", got, err)
	}
}

func TestANestedResourceKeepsClearOfARecordsPathsAndCountsUnderItsParent(t *testing.T) {
	all := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	posts := halogen.For[staffer]().NewResource[post]().
		Policy(halogen.Policy[post, staffer]{ViewAny: all, Create: all, Update: func(*post) auth.Ability[staffer] { return all() }, Delete: func(*post) auth.Ability[staffer] { return all() }}).
		Form(func(p *post) *form.Form { return form.New(form.NewFileUpload(&p.Title)) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		API(func(*post) *api.Access { return api.NewReadAccess() })
	notes := func() *halogen.Resource[postNote, staffer] {
		return halogen.For[staffer]().NewResource[postNote]().
			Policy(halogen.Policy[postNote, staffer]{ViewAny: all, Create: all, Update: func(*postNote) auth.Ability[staffer] { return all() }, Delete: func(*postNote) auth.Ability[staffer] { return all() }}).
			Table(func(n *postNote) *table.Table { return table.New(table.NewTextColumn(&n.Body)) }).
			ParentResource(posts, func(n *postNote) **post { return &n.Post })
	}
	for want, nested := range map[string]*halogen.Resource[postNote, staffer]{
		"halogen: the admin panel's create resource has the slug create, which a record's own path takes under its parent: give it another with Slug": notes().Slug("create"),
		"halogen: the admin panel: the files resource opens to the API under posts, whose records serve their files at /files: give it another Slug": notes().
			Slug("files").API(func(*postNote) *api.Access { return api.NewReadAccess() }),
		"halogen: the admin panel's post-notes resource: a nested resource needs ParentNavigationBadgeFunc instead of NavigationBadgeFunc": notes().
			NavigationBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) { return nil, nil }),
	} {
		err := halogen.NewPanel("admin", all).Renderer(halogentest.NewFixtureRenderer()).API(api.New()).Resources(posts, nested).Check()
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error %v doesn't say %q", err, want)
		}
	}
}

func TestARelationURLLeadsToTheRelationsPageOfTheRecord(t *testing.T) {
	bookshelf := func() *halogen.RelationManager[shelf, book, user] {
		return panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
			Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).HeaderActions().RecordActions()
	}
	build := func() *halogen.Resource[shelf, user] {
		return shelves().RecordSubNavigation(panels.NewSubNavigation[shelf]().View().Relation(bookshelf()))
	}
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(build(), books())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	ctx := client.Context()

	// Both may be built for the link alone.
	if got, err := build().RelationURLIn(ctx, panel, &shelf{ID: 7}, bookshelf()); err != nil || got != "http://localhost/admin/shelves/7/books" {
		t.Errorf("the shelf's books are at %q, %v", got, err)
	}
	pins := panels.NewRelationManager(func(s *shelf) *[]pin { return &s.Pins })
	if _, err := build().RelationURLIn(ctx, panel, &shelf{ID: 7}, pins); err == nil || err.Error() != "halogen: the shelves resource has no page for pins: list its manager in RecordSubNavigation" {
		t.Errorf("a relation without a page links with %v", err)
	}
	if _, err := build().RelationURL(ctx, &shelf{ID: 7}, bookshelf()); err == nil || !strings.Contains(err.Error(), "the context carries none") {
		t.Errorf("outside a request, the request's panel links with %v", err)
	}
}
