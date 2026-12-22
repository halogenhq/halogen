package staff

import (
	"context"
	"net/http"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// retract takes a post off the website while its writer corrects it.
type retract struct{}

func (retract) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Retract")
}

func (retract) Authorize(_ context.Context, user *models.User, post *models.Post) error {
	return auth.Allow(post.UserID == user.ID && post.Published)
}

func (retract) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Retracted."), model.Update(ctx, post, db.Values{"published": false})
}

// No role of The Forge changes records and creates none. A corrections panel
// of this test's own lets a writer correct and retract their own posts.
func corrections(t *testing.T) *laraveltest.Client {
	decide := func(allows bool) auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Allow(allows) }
	}
	posts := halogen.For[models.User]().NewResource[models.Post]().Slug("corrections").WithoutVersionCheck().
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		Policy(halogen.Policy[models.Post, models.User]{
			Owner:   "CorrectionPolicy",
			ViewAny: func() auth.Ability[models.User] { return decide(true) },
			View:    func(*models.Post) auth.Ability[models.User] { return decide(true) },
			Create:  func() auth.Ability[models.User] { return decide(false) },
			Update: func(post *models.Post) auth.Ability[models.User] {
				return func(_ context.Context, user *models.User) error { return auth.Allow(post.UserID == user.ID) }
			},
			Delete: func(*models.Post) auth.Ability[models.User] { return decide(false) },
		}).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RecordActions(action.NewRecordAction(retract{})).
		API(func(*models.Post) *api.Access { return api.NewReadAccess().Create().Update().Action[retract]() })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("corrections", policies.ViewPanel).Renderer(renderer).
		Tenant[models.Publication]().
		Resources(posts).
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).
		API(api.New())

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

func askForToken(browser *webtest.Client, scopes ...string) *webtest.Response {
	return browser.PostJSON("/corrections/forge/access-tokens", map[string]any{"name": "Script", "scopes": scopes, "resources": []string{}, "expiresInDays": 30})
}

func postTitled(t *testing.T, ctx context.Context, title, writer int64, slug string) *models.Post {
	t.Helper()
	post := models.Post{PublicationID: title, UserID: writer, Title: slug, Slug: slug, Visibility: models.VisibilityPublic}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return &post
}

func TestAWriterWhoCreatesNothingIsOfferedWhatThePolicyAllowsOnARecord(t *testing.T) {
	client := corrections(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx).ID
	writer, colleague := tests.Hire(t, ctx, models.RoleAuthor, "lan@example.com"), tests.Hire(t, ctx, models.RoleAuthor, "mai@example.com")
	browser := confirmed(client, writer)
	theirs := postTitled(t, ctx, forge, colleague.ID, "a-colleagues-post")

	askForToken(browser, "read", "write").AssertUnprocessable().AssertInvalid("scopes")
	askForToken(browser, "read").AssertOK()

	own := postTitled(t, ctx, forge, writer.ID, "ownership-in-practice")
	// The policy lets nobody delete, and Authorize refuses to retract a draft.
	askForToken(browser, "read", "write", "delete").AssertUnprocessable().AssertInvalid("scopes")
	askForToken(browser, "read", "write", "actions").AssertUnprocessable().AssertInvalid("scopes")
	token := askForToken(browser, "read", "write").AssertOK().JSON[struct {
		PlainText string `json:"plainText"`
	}]().PlainText

	const records = "/corrections/forge/api/corrections"
	script := client.NewBrowser().WithToken(token)
	at := func(post *models.Post) string { return records + "/" + strconv.FormatInt(post.ID, 10) }
	titled := map[string]any{"title": "Corrected"}
	script.PatchJSON(at(own), titled).AssertOK()
	script.PatchJSON(at(theirs), titled).AssertStatus(http.StatusForbidden)
	script.PostJSON(records, titled).AssertStatus(http.StatusForbidden)
	for post, want := range map[*models.Post]string{own: "Corrected", theirs: "a-colleagues-post"} {
		if stored, err := model.Find[models.Post](ctx, post.ID); err != nil || stored.Title != want {
			t.Errorf("post %d is titled %q, not %q (%v)", post.ID, stored.Title, want, err)
		}
	}

	if err := model.Update(ctx, own, db.Values{"published": true}); err != nil {
		t.Fatal(err)
	}
	askForToken(browser, "read", "write", "actions").AssertOK()
}

func TestARecordOfAnyTitleThatTheWriterWorksForOffersTheScope(t *testing.T) {
	client := corrections(t)
	ctx := client.Context()
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	writer := tests.Hire(t, ctx, models.RoleAuthor, "lan@example.com")
	browser := confirmed(client, writer)
	postTitled(t, ctx, anvil.ID, writer.ID, "from-the-anvil")

	// Another title's record offers nothing to someone who doesn't work for it.
	askForToken(browser, "read", "write").AssertUnprocessable().AssertInvalid("scopes")

	if err := model.Attach(ctx, &anvil, *writer); err != nil {
		t.Fatal(err)
	}
	askForToken(browser, "read", "write").AssertOK()
}
