package tenancy

import (
	"context"
	"net/http"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	barcodes "github.com/halogenhq/halogen-barcodes/go"
	maps "github.com/halogenhq/halogen-maps/go"
	medialibrary "github.com/halogenhq/halogen-media-library/go"
	signature "github.com/halogenhq/halogen-signature/go"
	tags "github.com/halogenhq/halogen-tags/go"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The billing hooks, with a fixture panel, the press desk at /press, and a
// provider that confirms The Forge's subscription alone: under a panel that
// requires a subscription, The Anvil's visits go to its billing page with a
// toast, its writes run nothing and its JSON requests get a 402, while its
// billing page, its logout and the pages and resources that say otherwise
// stay open. The publisher doesn't bill itself, so the reference app places
// no billing.

// It confirms The Forge alone.
type subscriptions struct{}

func (subscriptions) Billing(_ *web.Request, publication *models.Publication) *web.Response {
	return web.Redirect("https://billing.example.com/portal/" + publication.Slug)
}

func (subscriptions) IsSubscribed(_ context.Context, publication *models.Publication) (bool, error) {
	return publication.Slug == "forge", nil
}

// It stays open without a subscription.
type styleGuide struct{}

// Its sections and its style guide need no subscription.
func billedDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		TenantBillingProvider(subscriptions{}).
		RequiresTenantSubscription().
		Resources(admin.Tags(), admin.Categories().WithoutTenantSubscription()).
		Pages(
			halogen.NewPage[masthead]("Masthead", policies.ViewPanel).
				Form(func(*masthead) *form.Form { return form.New() }),
			halogen.NewPage[styleGuide]("Style guide", policies.ViewPanel).
				Form(func(*styleGuide) *form.Form { return form.New() }).
				WithoutTenantSubscription(),
		)
}

func TestThePanelBootsWithItsBilling(t *testing.T) {
	if err := billedDesk().Check(); err != nil {
		t.Fatal(err)
	}
}

func TestASubscribedTitleOpensItsPages(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	editor := tests.As(t, client, models.RoleEditor)

	editor.Get("/press/forge/tags").AssertOK()
	editor.Get("/press/forge/masthead").AssertOK().
		AssertProp("panel.tenant.menu.billing.label", "Billing").
		AssertProp("panel.tenant.menu.billing.icon", "credit-card").
		AssertProp("panel.tenant.menu.billing.url", "http://example.com/press/forge/billing")
}

func TestAnUnsubscribedTitlesVisitGoesToItsBillingWithAToast(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	editor := tests.As(t, client, models.RoleEditor)
	version := versionOf(t, editor.Get("/press/forge/masthead").AssertOK())

	editor.WithoutRedirects().WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).Get("/press/anvil/tags").
		AssertStatus(303).
		AssertRedirect("/press/anvil/billing")
	halogentest.AssertNotified(t, editor.Get("/press/forge/masthead").AssertOK(), schema.StatusWarning, "The Anvil has no active subscription")
	for _, path := range []string{"/press/anvil", "/press/anvil/masthead", "/press/anvil/tags/create"} {
		editor.WithoutRedirects().Get(path).AssertRedirect("/press/anvil/billing")
	}
}

func TestAResourceOrAPageThatNeedsNoSubscriptionStaysOpen(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	editor := tests.As(t, client, models.RoleEditor)

	editor.Get("/press/anvil/categories").AssertOK()
	editor.Get("/press/anvil/style-guide").AssertOK()
	editor.WithoutRedirects().Get("/press/anvil/tags").AssertRedirect("/press/anvil/billing")
}

func TestAnUnsubscribedTitlesWriteRunsNothing(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	ctx := client.Context()
	anvil := title(t, ctx, "anvil")
	tag := create(t, ctx, &models.Tag{PublicationID: anvil.ID, Name: "Soldering", Handle: "soldering"})
	editor := tests.As(t, client, models.RoleEditor)
	update := "/press/anvil/tags/" + strconv.FormatInt(tag.ID, 10)
	name := func() string {
		stored := client.Find[models.Tag](tag.ID)
		return stored.Name
	}

	editor.From("/press/anvil/tags").WithoutRedirects().WithHeader("If-Match", "*").PatchBody(update, "application/json", []byte(`{"name":"Reflow","handle":"reflow"}`)).
		AssertStatus(303).
		AssertRedirect("/press/anvil/billing")
	editor.WithHeader("Accept", "application/json").WithHeader("If-Match", "*").PatchJSON(update, map[string]any{"name": "Reflow", "handle": "reflow"}).
		AssertPaymentRequired()
	if got := name(); got != "Soldering" {
		t.Errorf("an unsubscribed title's write renamed the tag %q", got)
	}
}

func TestTheBillingPageAndTheLogoutStayOpen(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	version := versionOf(t, editor.Get("/press/forge/masthead").AssertOK())

	editor.Get("/press/anvil/billing").AssertRedirect("https://billing.example.com/portal/anvil")
	editor.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).Get("/press/anvil/billing").
		AssertConflict().
		AssertHeader("X-Inertia-Location", "https://billing.example.com/portal/anvil")
	editor.PostJSON("/press/logout", map[string]any{}).AssertFound()
}

// Its meetups need no subscription, and the agenda follows the panel. The meetups' venue select needs the venues,
// their map the asset module's components, their topics the Tags plugin's, their photos the Media library
// plugin's, whose page lists every title's, and their rooms' return the Signature plugin's.
func eventsDesk() *halogen.Panel[models.User] {
	renderer := react.New()
	meetups := admin.Meetups().WithoutTenantSubscription()

	return halogen.NewPanel("press", policies.ViewPanel).Renderer(renderer).
		Tenant[models.Publication]().
		TenantBillingProvider(subscriptions{}).
		RequiresTenantSubscription().
		Colors(halogen.NewColors().Register("chlorine", "#c9f31d")).
		Resources(meetups, admin.AgendaItems(meetups), admin.Venues(meetups)).
		Plugins(tags.New[models.User](), medialibrary.New[models.User]().AcrossTenants(), maps.New[models.User](), barcodes.New[models.User](),
			signature.NewPlugin[models.User]().Disk("local"))
}

func TestANestedResourceNeedsItsSubscriptionUnderItsParentsRecord(t *testing.T) {
	client := tests.New(t, withPanel(eventsDesk()))
	ctx := client.Context()
	meetup, err := model.Query[models.Meetup]().OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	item := create(t, ctx, &models.AgendaItem{MeetupID: meetup.ID, Title: "Lightning talks", StartsAt: "19:00:00"})
	count := func() int {
		n, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID).Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return n
	}
	before := count()
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	parent := "/press/anvil/meetups/" + strconv.FormatInt(meetup.ID, 10)

	editor.Get("/press/anvil/meetups").AssertOK()
	// The agenda's View page and its create answer through the meetup's
	// record's routes, which the meetups' gate alone would let through.
	editor.Get(parent + "/agenda-items/" + strconv.FormatInt(item.ID, 10)).AssertRedirect("/press/anvil/billing")
	editor.Get(parent + "/agenda-items").AssertRedirect("/press/anvil/billing")
	editor.WithHeader("Accept", "application/json").PostJSON(parent+"/agenda-items", map[string]any{"title": "Closing words", "starts_at": "21:00:00"}).
		AssertPaymentRequired()
	if got := count(); got != before {
		t.Errorf("an unsubscribed title's create added %d agenda items", got-before)
	}
}

// Its tags alone need the subscription, on its pages as for a program.
func programsDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		TenantBillingProvider(subscriptions{}).
		AccessTokens(admin.AccessTokens).
		Conversations(admin.Conversations).
		Assistant(assistant.New()).
		API(api.New().Search()).
		MCP(mcp.New()).
		Resources(
			admin.Tags().RequiresTenantSubscription().
				GloballySearchableAttributes(func(t *models.Tag) []any { return []any{&t.Name} }).
				AI(func(*models.Tag) *ai.Access { return ai.NewReadAccess().Update() }).
				API(func(*models.Tag) *api.Access { return api.NewReadAccess().Update() }),
			admin.Categories().
				GloballySearchableAttributes(func(c *models.Category) []any { return []any{&c.Name} }).
				API(func(*models.Category) *api.Access { return api.NewReadAccess() }),
		)
}

func TestAProgramOfAnUnsubscribedTitleReachesWhatNeedsNoSubscriptionAlone(t *testing.T) {
	client := tests.New(t, withPanel(programsDesk()))
	ctx := client.Context()
	anvil := title(t, ctx, "anvil")
	tag := create(t, ctx, &models.Tag{PublicationID: anvil.ID, Name: "Soldering", Handle: "soldering"})
	create(t, ctx, &models.Category{PublicationID: anvil.ID, Name: "Soldering"})
	editor := tests.Staff(t, ctx, models.RoleEditor)
	script := halogentest.NewAPI(t, client, "press", "/press/anvil/api", editor).Scopes(ai.ScopeRead, ai.ScopeWrite)
	agent := halogentest.NewMCP(t, client, "press", "/press/anvil/mcp", editor).Scopes(ai.ScopeRead, ai.ScopeWrite)

	script.Index("tags").AssertPaymentRequired()
	script.Patch("tags", tag.ID, map[string]any{"name": "Reflow"}).AssertPaymentRequired()
	script.Index("categories").AssertOK()
	agent.Tool("list-records", map[string]any{"resource": "tags"}).AssertToolError("subscription_required")
	agent.Tool("update-record", map[string]any{"resource": "tags", "key": tag.ID, "version": 1, "values": map[string]any{"name": "Reflow"}}).
		AssertToolError("subscription_required")
	agent.Tool("list-records", map[string]any{"resource": "categories"}).AssertOK()
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("update-record", map[string]any{"resource": "tags", "key": tag.ID, "version": 1, "values": map[string]any{"name": "Reflow"}}),
		halogentest.TextReply("It needs the subscription."),
	)
	halogentest.NewAssistant(t, client, "/press/anvil", editor).Send("Rename it").AssertNothingProposed()
	if stored := client.Find[models.Tag](tag.ID); stored.Name != "Soldering" {
		t.Errorf("an unsubscribed title's program renamed the tag %q", stored.Name)
	}

	for name, answer := range map[string]*webtest.Response{
		"the API's search": script.Search("Soldering"),
		"the palette":      tests.AsUser(client.NewBrowser(), editor).GetJSON("/press/anvil/global-search?search=Soldering"),
	} {
		groups := answer.AssertOK().JSON[[]halogen.GlobalSearchGroup]()
		if len(groups) != 1 || groups[0].Resource != "categories" {
			t.Errorf("%s finds %+v", name, groups)
		}
	}

	// The subscribed title's program goes on.
	halogentest.NewAPI(t, client, "press", "/press/forge/api", editor).Index("tags").AssertOK()
}

// Its staff need no subscription, and the sections that they cover do.
func beatsDesk() *halogen.Panel[models.User] {
	panels := halogen.For[models.User]()
	staff := panels.NewResource[models.User]().Slug("staff").
		WithoutTenantScope().
		Policy(halogen.Policy[models.User, models.User]{
			ViewAny: policies.ViewAnyStaff, View: policies.ViewStaffMember, Create: policies.InviteStaff, Update: policies.UpdateStaffMember, Delete: policies.DeleteStaffMember,
		}).
		API(func(u *models.User) *api.Access { return api.NewReadAccess().Update().RelationManager(&u.Categories) }).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
		RelationManagers(panels.NewRelationManager(func(u *models.User) *[]models.Category { return &u.Categories }).
			RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
			Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
			HeaderActions(action.NewAttachAction()).
			ToolbarActions(action.NewDetachBulkAction()))

	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		TenantBillingProvider(subscriptions{}).
		AccessTokens(admin.AccessTokens).
		API(api.New()).
		Resources(staff, admin.Categories().RequiresTenantSubscription())
}

func TestAProgramOfAnUnsubscribedTitleLinksNoneOfWhatNeedsTheSubscription(t *testing.T) {
	client := tests.New(t, withPanel(beatsDesk()))
	ctx := client.Context()
	anvil := title(t, ctx, "anvil")
	section := create(t, ctx, &models.Category{PublicationID: anvil.ID, Name: "Soldering"})
	manager, writer := tests.Staff(t, ctx, models.RoleAdmin), tests.Staff(t, ctx, models.RoleAuthor)
	script := halogentest.NewAPI(t, client, "press", "/press/anvil/api", manager).Scopes(ai.ScopeRead, ai.ScopeWrite)
	path := "/staff/" + writer.AuthIdentifier() + "/relationships/categories"

	script.Index("staff").AssertOK()
	for _, method := range []string{http.MethodPost, http.MethodDelete} {
		halogentest.AssertProblemStatus(t, script.Request(method, path, map[string]any{"keys": []int64{section.ID}}), http.StatusPaymentRequired)
	}
	if links, err := db.Table("category_user").WhereEq("category_id", section.ID).Count(ctx); err != nil || links != 0 {
		t.Errorf("an unsubscribed title's program linked %d sections: %v", links, err)
	}

	paths := script.OpenAPI().AssertOK().JSON[struct {
		Paths map[string]map[string]struct {
			Responses map[string]any `json:"responses"`
		} `json:"paths"`
	}]().Paths
	for path, gated := range map[string]bool{"/staff": false, "/staff/{key}": false, "/staff/{key}/relationships/categories": true} {
		for method, operation := range paths[path] {
			if _, documented := operation.Responses["402"]; documented != gated {
				t.Errorf("%s %s documents a 402: %t", method, path, documented)
			}
		}
	}
}

type sectionPick struct {
	CategoryID int64            `json:"category_id"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

type beatInput struct {
	CategoryID int64                  `json:"category_id"`
	Category   *models.Category       `json:"category,omitzero" model:"belongs_to"`
	Others     db.JSON[[]sectionPick] `json:"others"`
}

type giveBeat struct{}

func (giveBeat) Definition(d *action.Definition[models.User, beatInput]) *action.Definition[models.User, beatInput] {
	return d.Schema(func(in *beatInput) []form.Component {
		return []form.Component{
			form.NewSelect(&in.CategoryID).Relationship(&in.Category, &in.Category.Name).CreateOptionForm(),
			form.NewRepeater(&in.Others).Schema(func(pick *sectionPick) []form.Component {
				return []form.Component{form.NewSelect(&pick.CategoryID).Relationship(&pick.Category, &pick.Category.Name).CreateOptionForm()}
			}),
		}
	})
}

func (giveBeat) Authorize(context.Context, *models.User, *models.User) error { return nil }

func (giveBeat) Handle(context.Context, *models.User, *models.User, beatInput) (*action.Result, error) {
	return nil, nil
}

// Its sections alone need the subscription, and its posts and its staff choose one.
func sectionsDesk() *halogen.Panel[models.User] {
	panels := halogen.For[models.User]()
	posts := panels.NewResource[models.Post]().
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts, View: policies.ViewPost, Create: policies.CreatePost, Update: policies.UpdatePost, Delete: policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required(), form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name))
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextInputColumn(&p.Title),
				table.NewSelectColumn(&p.CategoryID).Relationship(&p.Category, &p.Category.Name),
			).
				Filters(
					table.NewRelationshipSelectFilter(&p.Category, &p.Category.Name).Searchable(),
					table.NewRelationshipSelectFilter(&p.Subcategory, &p.Subcategory.Name),
				).
				Board(table.NewBoard(&p.CategoryID).Relationship(&p.Category, &p.Category.Name))
		})
	staff := panels.NewResource[models.User]().Slug("staff").
		WithoutTenantScope().
		Policy(halogen.Policy[models.User, models.User]{
			ViewAny: policies.ViewAnyStaff, View: policies.ViewStaffMember, Create: policies.InviteStaff, Update: policies.UpdateStaffMember, Delete: policies.DeleteStaffMember,
		}).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
		RecordActions(action.NewRecordAction(giveBeat{})).
		RelationManagers(panels.NewRelationManager(func(u *models.User) *[]models.Post { return &u.Posts }).
			Form(func(p *models.Post) *form.Form {
				return form.New(form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).CreateOptionForm().TableSelect())
			}).
			Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }))

	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		TenantBillingProvider(subscriptions{}).
		Resources(posts, staff, admin.Categories().RequiresTenantSubscription())
}

func TestWhatNeedsTheSubscriptionIsNoOptionWithoutIt(t *testing.T) {
	client := tests.New(t, withPanel(sectionsDesk()))
	ctx := client.Context()
	manager := tests.Staff(t, ctx, models.RoleAdmin)
	browser := tests.AsUser(client.NewBrowser(), manager)
	for _, slug := range []string{"forge", "anvil"} {
		owner := title(t, ctx, slug)
		create(t, ctx, &models.Category{PublicationID: owner.ID, Name: "Soldering"})
		post := create(t, ctx, &models.Post{PublicationID: owner.ID, UserID: manager.ID, Title: "Forging in the cold", Slug: slug + "-cold"})
		posts, member := "/press/"+slug+"/posts", "/press/"+slug+"/staff/"+manager.AuthIdentifier()
		status := http.StatusOK
		if slug == "anvil" {
			status = http.StatusPaymentRequired
		}

		for _, path := range []string{
			posts + "/filters/category/options",
			posts + "/columns/category_id/options",
			member + "/actions/give-beat/fields/category_id/options",
			member + "/actions/give-beat/fields/others.category_id/options",
			member + "/relations/posts/fields/category_id/options",
			member + "/relations/posts/fields/category_id/table",
			member + "/actions/give-beat/fields/category_id/option-form",
			member + "/actions/give-beat/fields/others.category_id/option-form",
			member + "/relations/posts/fields/category_id/option-form",
		} {
			if got := browser.GetJSON(path); got.Status != status {
				t.Errorf("%s answers %d, want %d", path, got.Status, status)
			}
		}
		// The list leaves out the options that come with its filters, and its board's columns.
		for _, path := range []string{posts, posts + "?layout=board"} {
			if got := strings.Contains(browser.Get(path).AssertOK().Body, "Soldering"); got != (slug == "forge") {
				t.Errorf("%s holds a section's name: %t", path, got)
			}
		}
		browser.WithHeader("If-Match", "*").PatchJSON(posts+"/"+strconv.FormatInt(post.ID, 10)+"/columns/title", map[string]any{"value": "Forging in the heat"}).AssertOK()
		if stored := client.Find[models.Post](post.ID); stored.Title != "Forging in the heat" {
			t.Errorf("the cell of %s holds %q", slug, stored.Title)
		}
	}
}
