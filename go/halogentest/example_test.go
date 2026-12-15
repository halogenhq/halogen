package halogentest_test

import (
	"context"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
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

// An application runs the smoke cases, each on its seed in a database of its
// own.
func ExampleHTTPCases_RunEach() {
	var (
		t      *testing.T                                                         // the test's
		newApp func(t testing.TB, with ...laraveltest.Option) *laraveltest.Client // the application's
	)
	cases := halogentest.ReadHTTPCases(t, "../../../conformance/http")
	smoke := slices.DeleteFunc(cases.Names(), func(name string) bool { return !strings.HasPrefix(name, "smoke/") })
	cases.RunEach(t, smoke, nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, halogentest.ActAs) {
		client := newApp(t, laraveltest.Env(env))
		return client, halogentest.ActAsFirst[User](t, client.Context(), "role")
	})
}

// The assertions on a list chain, and take a record's route key.
func ExampleReadList() {
	var (
		t      *testing.T      // the test's
		editor *webtest.Client // a browser that an editor is logged in to
	)
	halogentest.ReadList(t, editor.Get("/admin/posts?filter[status]=draft").AssertOK()).
		AssertCanSeeTableRecords(58, 2).
		AssertTableFilterExists("status").
		AssertRecordActionVisible(58, "publish")
}

// A relation manager's tab sends its requests from its record's page.
func ExampleReadRelationManager() {
	var (
		t      *testing.T      // the test's
		editor *webtest.Client // a browser that an editor is logged in to
	)
	comments := halogentest.NewRelationManager("/admin/posts/58", "comments")
	comments.Store(editor, map[string]any{"body": "Ready to publish."}).AssertFound()
	halogentest.ReadRelationManager(t, comments.Page(editor), "comments").
		AssertCanSeeTableRecords(61).
		AssertRecordActionVisible(61, "approve")
}

// The page that follows a write shows its toast.
func ExampleAssertNotified() {
	var (
		t      *testing.T      // the test's
		editor *webtest.Client // a browser that an editor is logged in to
	)
	page := editor.Get("/admin/posts/58/edit").AssertOK()
	halogentest.AssertHeaderActionVisible(t, page, "publish")
	halogentest.AssertRecordActionEnabled(t, page, "delete")

	editor.From("/admin/posts/58/edit").PutJSON("/admin/posts/58", map[string]any{"title": "Rust in 2027"}).AssertFound()
	halogentest.AssertNotified(t, editor.Get("/admin/posts/58/edit"), schema.StatusSuccess, "Saved.")
}
