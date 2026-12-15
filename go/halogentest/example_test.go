package halogentest_test

import (
	"context"
	"fmt"
	"io"
	"slices"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type User struct {
	ID      int64  `json:"id"`
	Role    string `json:"role"`
	IsStaff bool   `json:"is_staff"`
}

func (u User) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (User) AuthPassword() string      { return "" }
func (User) AuthRememberToken() string { return "" }

func Staff() auth.Ability[User] {
	return func(_ context.Context, user *User) error { return auth.Allow(user.IsStaff) }
}

type Post struct {
	ID     int64  `json:"id"`
	Title  string `json:"title"`
	Status string `json:"status"`
}

// The examples keep their posts in memory, since the module names no database driver.
type posts []Post

func (posts) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id"}, Filterable: []string{"status"}}
}

func (p posts) Records(_ context.Context, query halogen.SourceQuery, _ *User) (halogen.SourcePage[Post], error) {
	status, filtered := query.Filters["status"]
	rows := slices.DeleteFunc(slices.Clone(p), func(post Post) bool { return filtered && post.Status != status.Value })

	return halogen.SourcePage[Post]{Rows: rows, Total: new(len(rows))}, nil
}

func (p posts) Find(_ context.Context, key string, _ *User) (*Post, error) {
	i := slices.IndexFunc(p, func(post Post) bool { return strconv.FormatInt(post.ID, 10) == key })
	if i < 0 {
		return nil, nil
	}

	return &p[i], nil
}

func (p posts) Update(ctx context.Context, key, _ string, data *form.FormData[Post], user *User) (halogen.Stored[Post], error) {
	post, err := p.Find(ctx, key, user)
	if title, ok := data.Get(&data.Record().Title); ok && post != nil {
		post.Title = title
	}

	return halogen.Stored[Post]{Record: post}, err
}

type publish struct{}

func (publish) Definition(d *action.Definition[Post, struct{}]) *action.Definition[Post, struct{}] {
	return d
}

func (publish) Authorize(context.Context, *User, *Post) error { return nil }

func (publish) Handle(context.Context, *Post, *User, struct{}) (*action.Result, error) {
	return action.None(), nil
}

// An example runs without a test, whose context and output an application needs.
type exampleT struct{ *testing.T }

func (exampleT) Context() context.Context { return context.Background() }
func (exampleT) Output() io.Writer        { return io.Discard }

// A browser that an editor is logged in to, on a panel of three posts.
func newEditor(t testing.TB) *laraveltest.Client {
	store := posts{
		{ID: 2, Title: "Components at the edge", Status: "draft"},
		{ID: 57, Title: "Rust in production", Status: "published"},
		{ID: 58, Title: "Rust in 2026", Status: "draft"},
	}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", Staff).Renderer(renderer).Resources(
		halogen.NewStoreResource[Post, User](store, func(p *Post) *int64 { return &p.ID }).
			Policy(halogen.Policy[Post, User]{ViewAny: Staff, Update: func(*Post) auth.Ability[User] { return Staff() }}).
			Form(func(p *Post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
			Table(func(p *Post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title)).
					Filters(table.NewSelectFilter(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")))
			}).
			WithoutCreatePage().
			WithoutViewPage().
			RecordActions(action.NewEditAction(), action.NewRecordAction(publish{})).
			EditHeaderActions(action.NewRecordAction(publish{})),
	)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})

	return client.ActingAs(&User{ID: 1, Role: "editor", IsStaff: true})
}

// A panel that doesn't boot fails the test with each of its problems.
func ExampleAssertPanelBoots() {
	t := new(testing.T) // the test's
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", Staff).Renderer(halogentest.NewFixtureRenderer()))

	fmt.Println(t.Failed())
	// Output: false
}

// An export's file starts with a byte order mark, which the rows leave out.
func ExampleReadCSV() {
	t := new(testing.T) // the test's

	fmt.Println(halogentest.ReadCSV(t, []byte("\ufeffTitle,Status\r\nRust in 2027,Draft\r\n")))
	// Output: [[Title Status] [Rust in 2027 Draft]]
}

// A case is named by its path, and acts as one of the seed's personas.
func ExampleReadHTTPCases() {
	t := new(testing.T) // the test's
	cases := halogentest.ReadHTTPCases(t, "../../conformance/http")

	fmt.Println(cases.Case(t, "smoke/orders").Persona())
	// Output: admin
}

// The assertions on a list chain, and take a record's route key.
func ExampleReadList() {
	t := exampleT{new(testing.T)} // the test's
	editor := newEditor(t)        // a browser that an editor is logged in to
	list := halogentest.ReadList(t, editor.Get("/admin/posts?filter[status]=draft").AssertOK()).
		AssertCanSeeTableRecords(58, 2).
		AssertCanNotSeeTableRecords(57).
		AssertTableFilterExists("status").
		AssertRecordActionVisible(58, "publish")

	fmt.Println(list.Keys(), t.Failed())
	// Output: [2 58] false
}

// The page that follows a write shows its toast.
func ExampleAssertNotified() {
	t := exampleT{new(testing.T)} // the test's
	editor := newEditor(t)        // a browser that an editor is logged in to
	page := editor.Get("/admin/posts/58/edit").AssertOK()
	halogentest.AssertHeaderActionVisible(t, page, "publish")
	halogentest.AssertRecordActionEnabled(t, page, "publish")

	saved := editor.From("/admin/posts/58/edit").PatchJSON("/admin/posts/58", map[string]any{"title": "Rust in 2027"}).AssertOK()
	halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Post saved")

	fmt.Println(t.Failed())
	// Output: false
}
