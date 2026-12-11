package posts

import (
	"context"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

func TestAPrecognitiveRunValidatesTheModalAndRunsNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor").
		WithHeader("Precognition", "true")

	editor.PostJSON("/admin/forge/posts/5/actions/delete", map[string]any{}).
		AssertNoContent().
		AssertHeader("Precognition-Success", "true")
	postWithID(t, ctx, 5)

	editor.PostJSON("/admin/forge/posts/5/actions/publish?version=0", map[string]any{}).
		AssertNoContent().
		AssertHeader("Precognition-Success", "true")
	editor.PostJSON("/admin/forge/posts/5/actions/publish?version=0", map[string]any{"published_at": "2018-01-01T00:00:00Z"}).
		AssertUnprocessable().
		AssertInvalid("published_at")
	editor.PostJSON("/admin/forge/posts/bulk-actions/publish-selected", map[string]any{"keys": []string{"4"}, "input": map[string]any{}}).
		AssertNoContent()
	if postWithID(t, ctx, 5).Published || postWithID(t, ctx, 4).Published {
		t.Fatal("a precognitive run published a post")
	}
}

func TestPublishingMovesThePostsVersion(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	before := postWithID(t, ctx, 5).LockVersion

	state := halogentest.AssertRecordActionVisible(t, editor.Get("/admin/forge/posts/5/edit").AssertOK(), "", "publish")
	halogentest.CallActionAsShown(editor.WithoutRedirects(), "/admin/forge/posts/5", "publish", *state.Version, nil).AssertFound()
	if after := postWithID(t, ctx, 5).LockVersion; after != before+1 {
		t.Fatalf("the publish left the version at %d, from %d", after, before)
	}

	// An edit form opened before the publish is stale.
	editor.WithoutRedirects().From("/admin/forge/posts/5/edit").
		PatchJSON("/admin/forge/posts/5", map[string]any{"title": "Overwritten", "version": strconv.FormatInt(before, 10)}).
		AssertFound()
	if post := postWithID(t, ctx, 5); post.Title == "Overwritten" || !post.Published {
		t.Fatalf("a save from before the publish left %+v", post)
	}
}

func TestTheFormStateOfAFormActionIsTheBrowsersJSON(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	editor.PostJSON("/admin/forge/posts/form-actions/publish-now", map[string]any{
		"action": "update",
		"key":    "5",
		"state":  map[string]any{"title": "TypeScript 6", "published": false, "reading_time": 7},
	}).AssertOK().AssertJSONPath("state.published", true)
}

func TestAFieldsActionRunsForThoseWhoSeeTheField(t *testing.T) {
	client := onWire(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	run := map[string]any{"action": "update", "key": "5", "state": map[string]any{"title": "TypeScript 6", "fee": 500}}

	actAs(client.Client.NewBrowser(), "editor").PostJSON("/wire/forge/posts/form-actions/waive-fee", run).AssertNotFound()
	actAs(client.Client.NewBrowser(), "admin").PostJSON("/wire/forge/posts/form-actions/waive-fee", run).
		AssertOK().
		AssertJSONPath("state.fee", float64(0))
}

func TestARunThatComparesVersionsHoldsEachRecordInATransactionOfItsOwn(t *testing.T) {
	var runs []run
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, wire(&runs))
	}))
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	versions := map[string]string{}
	for _, key := range []int64{4, 5} {
		versions[strconv.FormatInt(key, 10)] = strconv.FormatInt(postWithID(t, ctx, key).LockVersion, 10)
	}

	// The wire panel runs no transaction of its own, and the selection names
	// a post twice.
	editor.WithoutRedirects().
		PostJSON("/wire/forge/posts/bulk-actions/locked-run", map[string]any{"keys": []string{"4", "5", "4"}, "versions": versions}).
		AssertFound()
	if len(runs) != 2 || runs[0] != (run{key: 4, held: true}) || runs[1] != (run{key: 5, held: true}) {
		t.Fatalf("the runs were %+v, not one on each post, each in its transaction", runs)
	}
}

// run is a run of lockedRun on the post whose key is key, which held is
// whether a transaction held the post's lock through.
type run struct {
	key  int64
	held bool
}

// lockedRun is a bulk action that compares each post's version with the
// list's, and notes its runs.
type lockedRun struct {
	runs *[]run
}

func (lockedRun) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.RequiresVersion()
}

func (lockedRun) Authorize(context.Context, *models.User, *models.Post) error {
	return nil
}

func (a lockedRun) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) error {
	*a.runs = append(*a.runs, run{key: post.ID, held: db.InTransaction(ctx)})

	return nil
}

// waiveFee clears the fee of the post's form, from beside the fee.
type waiveFee struct{}

func (waiveFee) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d
}

func (waiveFee) Authorize(context.Context, *models.User, *models.Post) error {
	return nil
}

func (waiveFee) Handle(_ context.Context, state *form.State, p *models.Post, _ *models.User) (*action.Result, error) {
	state.Set(&p.Fee, new(int64(0)))

	return action.None(), nil
}

// onWire returns the Forge's client with the wire panel beside its own.
func onWire(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, wire(new([]run)))
	}))
}

// wire is a panel of runs that the page hides or that race: it runs no
// transaction of its own, the fee's action is the admins' alone, as the fee
// is, and its toolbar's run compares versions and notes its runs in runs.
func wire(runs *[]run) *halogen.Panel[models.User] {
	return halogen.NewPanel("wire", policies.ViewPanel()).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(halogen.NewResource[models.Post, models.User]().
			TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
			Version(func(p *models.Post) *int64 { return &p.LockVersion }).
			Policy(halogen.Policy[models.Post, models.User]{
				ViewAny: policies.ViewAnyPosts,
				Create:  policies.CreatePost,
				View:    policies.ViewPost,
				Update:  policies.UpdatePost,
				Delete:  policies.DeletePost,
			}).
			Form(func(p *models.Post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Title).Required(),
					form.NewTextInput(&p.Fee).VisibleFor(policies.ViewFee).SuffixAction(action.NewFormAction(waiveFee{})),
				)
			}).
			Table(func(p *models.Post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title))
			}).
			ToolbarActions(action.NewBulkAction(lockedRun{runs: runs})))
}

func TestAPostPublishedWithoutADateGoesOutAtOnce(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	editor.WithoutRedirects().
		PatchJSON("/admin/forge/posts/5", map[string]any{"title": "TypeScript 6", "published": true, "published_at": nil}).
		AssertFound()
	if post := postWithID(t, ctx, 5); !post.Published || post.PublishedAt == nil {
		t.Fatalf("the post was saved published at %v", post.PublishedAt)
	}
}
