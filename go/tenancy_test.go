package halogen_test

import (
	"context"
	"net/url"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The panels of these tests are fixtures of misuse: a magazine's editors and
// its articles, remarks and gatherings, set up in each way that the panel
// refuses at boot.

type magazine struct {
	ID   int64  `json:"id"`
	Slug string `json:"slug"`
	Name string `json:"name"`
}

func (m magazine) TenantName() string { return m.Name }

type editor struct {
	ID int64 `json:"id"`
}

func (e editor) AuthIdentifier() string    { return strconv.FormatInt(e.ID, 10) }
func (e editor) AuthPassword() string      { return "" }
func (e editor) AuthRememberToken() string { return "" }

func (e *editor) Tenants(context.Context) ([]magazine, error) { return nil, nil }

func (e *editor) CanAccessTenant(context.Context, *magazine) (bool, error) { return false, nil }

type article struct {
	ID         int64  `json:"id"`
	Title      string `json:"title"`
	MagazineID int64  `json:"magazine_id"`
	Words      int32  `json:"words"`

	Magazine *magazine `json:"magazine,omitzero" model:"belongs_to"`
	Remarks  []remark  `json:"remarks,omitzero" model:"has_many"`
}

type remark struct {
	ID        int64  `json:"id"`
	Body      string `json:"body"`
	ArticleID int64  `json:"article_id"`

	Article *article `json:"article,omitzero" model:"belongs_to"`
}

type gathering struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`

	Magazines []magazine `json:"magazines,omitzero" model:"belongs_to_many"`
}

func editors() auth.Ability[editor] {
	return func(context.Context, *editor) error { return nil }
}

func openTo[M any]() halogen.Policy[M, editor] {
	all := func() auth.Ability[editor] { return editors() }
	each := func(*M) auth.Ability[editor] { return editors() }

	return halogen.Policy[M, editor]{ViewAny: all, Create: all, Update: each, Delete: each}
}

func articles() *halogen.Resource[article, editor] {
	return halogen.NewResource[article, editor]().Policy(openTo[article]()).
		TenantOwnershipRelationship(func(a *article) *int64 { return &a.MagazineID }).
		Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
}

func remarks() *halogen.Resource[remark, editor] {
	return halogen.NewResource[remark, editor]().Policy(openTo[remark]()).
		TenantOwnershipRelationship(func(r *remark) **article { return &r.Article }).
		Table(func(r *remark) *table.Table { return table.New(table.NewTextColumn(&r.Body)) })
}

// magazines returns a panel whose tenants are magazines, with a renderer.
func magazines() *halogen.Panel[editor] {
	return halogen.NewPanel("admin", editors()).Renderer(halogentest.NewFixtureRenderer()).Tenant[magazine]()
}

// refuses asserts that an application with panel fails to start, saying each of want.
func refuses(t *testing.T, panel *halogen.Panel[editor], want ...string) {
	t.Helper()
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("the application started")
	}
	for _, part := range want {
		if !strings.Contains(err.Error(), part) {
			t.Errorf("the boot error doesn't say %q:\n%s", part, err)
		}
	}
}

func TestAPanelWithTenantsBoots(t *testing.T) {
	panel := magazines().TenantSlugAttribute(func(m *magazine) *string { return &m.Slug }).TenantRoutePrefix("magazine").
		Resources(articles(), remarks())
	if err := panel.Check(); err != nil {
		t.Fatal(err)
	}
}

func TestTheTenancySettersNeedTenants(t *testing.T) {
	panel := halogen.NewPanel("admin", editors()).Renderer(halogentest.NewFixtureRenderer()).
		TenantRoutePrefix("magazine").TenantDomain("{tenant}.example.com").RequiresTenantSubscription()
	refuses(t, panel,
		"it sets TenantRoutePrefix without tenants",
		"it sets TenantDomain without tenants",
		"it sets RequiresTenantSubscription without tenants",
	)
}

func TestATenantDomainIsAHostAndTakesNothingThatShapesAPath(t *testing.T) {
	refuses(t, magazines().TenantDomain("https://{tenant}.example.com"),
		`its tenant domain "https://{tenant}.example.com" isn't a host with one {tenant} label`)
	refuses(t, magazines().TenantDomain("{tenant}.example.com").TenantRoutePrefix("magazine").TenantSlugAttribute(func(m *magazine) *string { return &m.Slug }),
		"where TenantRoutePrefix has no path to shape",
		"where TenantSlugAttribute has no path to shape",
	)
}

func TestTheTenantsPathsAreOneSegmentEach(t *testing.T) {
	refuses(t, magazines().TenantRoutePrefix("a/b").TenantBillingProvider(subscriptions{}).TenantBillingRouteSlug("pay now"),
		`the tenants' route prefix "a/b" isn't one path segment`,
		`the tenants' billing route slug "pay now" isn't one path segment`,
	)
}

func TestASlugAttributeIsAColumnOfTheTenants(t *testing.T) {
	refuses(t, magazines().TenantSlugAttribute(func(a *article) *string { return &a.Title }),
		"its tenant slug attribute is a column of article, and its tenants are magazine")
}

// subscriptions bills the magazines, of which none is subscribed.
type subscriptions struct{}

func (subscriptions) Billing(*web.Request, *magazine) *web.Response {
	return web.Redirect("https://billing.example.com")
}

func (subscriptions) IsSubscribed(context.Context, *magazine) (bool, error) { return false, nil }

// gatheringBills bills another model than the panel's tenants.
type gatheringBills struct{}

func (gatheringBills) Billing(*web.Request, *gathering) *web.Response { return web.NoContent() }

func (gatheringBills) IsSubscribed(context.Context, *gathering) (bool, error) {
	return true, nil
}

func TestASubscriptionNeedsAProviderOfTheTenants(t *testing.T) {
	refuses(t, magazines().RequiresTenantSubscription(),
		"halogen: the admin panel: the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with TenantBillingProvider")
	refuses(t, magazines().Resources(articles().WithoutTenantSubscription(), remarks().RequiresTenantSubscription()).
		Pages(halogen.NewPage[preferences, editor]("Style guide", func() auth.Ability[editor] { return editors() }).RequiresTenantSubscription()),
		"halogen: the admin panel: the articles resource, the remarks resource and the style-guide page say whether a tenant's subscription is required, which no billing provider confirms: add one with TenantBillingProvider")
	refuses(t, magazines().TenantBillingProvider(gatheringBills{}),
		"its billing provider bills gathering, and its tenants are magazine")
	refuses(t, magazines().TenantBillingProvider(subscriptions{}).TenantBillingRouteSlug("articles").Resources(articles()),
		"its tenants' billing route slug articles is a resource's or a page's")
}

type lockMagazine struct{}

func (lockMagazine) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Lock")
}

func (lockMagazine) Authorize(context.Context, *editor) error { return nil }

func (lockMagazine) Handle(context.Context, *editor, struct{}) (*action.Result, error) {
	return action.Success("Locked."), nil
}

func TestTheTenantMenuRefusesALinkToNowhereAndAnActionTwice(t *testing.T) {
	refuses(t, magazines().TenantMenuItems(
		navigation.NewMenuItem[editor]("Style guide"),
		navigation.NewActionMenuItem[editor](action.NewUserMenuAction(lockMagazine{})),
		navigation.NewActionMenuItem[editor](action.NewUserMenuAction(lockMagazine{})),
	),
		"the admin panel's tenant menu: the Style guide user menu item leads nowhere",
		"the admin panel's tenant menu has the action lock-magazine twice",
	)
}

func TestEveryResourceOfAPanelWithTenantsSaysWhoseItsRecordsAre(t *testing.T) {
	shared := halogen.NewResource[article, editor]().Policy(openTo[article]()).
		Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	refuses(t, magazines().Resources(shared),
		"the admin panel's articles resource doesn't say which tenant owns its records")
	refuses(t, halogen.NewPanel("admin", editors()).Renderer(halogentest.NewFixtureRenderer()).Resources(articles()),
		"articles resource's records belong to tenants, and the admin panel has none")
}

func TestATenantsColumnHoldsItsKeyAndNoUserWritesIt(t *testing.T) {
	words := halogen.NewResource[article, editor]().Policy(openTo[article]()).
		TenantOwnershipRelationship(func(a *article) *int32 { return &a.Words }).
		Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	refuses(t, magazines().Resources(words), "tenant column words holds a int32, and the key of its tenants, magazine, is a int64")

	written := articles().
		Form(func(a *article) *form.Form {
			return form.New(form.NewTextInput(&a.Title), form.NewTextInput(&a.MagazineID))
		}).
		Table(func(a *article) *table.Table {
			return table.New(table.NewTextColumn(&a.Title), table.NewTextColumn(&a.MagazineID).Searchable()).
				Filters(table.NewSelectFilter(&a.MagazineID).Options(schema.SelectOption{Value: "1", Label: "The Forge"}))
		})
	refuses(t, magazines().Resources(written),
		"its form field magazine_id writes the column magazine_id, which holds the record's tenant",
		"its column magazine_id searches the column magazine_id",
		"its filter magazine_id filters by the column magazine_id",
	)
}

func TestARecordOwnedThroughAParentNeedsTheParentsOwner(t *testing.T) {
	refuses(t, magazines().Resources(remarks()),
		"the admin panel's remarks resource is owned through article, and no resource of the panel owns article's records for a tenant")

	unique := remarks().Form(func(r *remark) *form.Form { return form.New(form.NewTextInput(&r.Body).Unique()) })
	refuses(t, magazines().Resources(articles(), unique),
		"it checks that body is unique across every tenant, since its records are owned through article")

	throughMany := halogen.NewResource[article, editor]().Policy(openTo[article]()).
		TenantOwnershipRelationship(func(a *article) *[]remark { return &a.Remarks }).
		Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	refuses(t, magazines().Resources(throughMany), "it's owned through remarks, a has_many relationship")
}

func TestARecordOwnedThroughAJoinTableLinksTheTenants(t *testing.T) {
	gatherings := halogen.NewResource[gathering, editor]().Policy(openTo[gathering]()).
		TenantOwnershipRelationship(func(g *gathering) *[]magazine { return &g.Magazines }).
		Table(func(g *gathering) *table.Table { return table.New(table.NewTextColumn(&g.Title)) })
	if err := magazines().Resources(gatherings).Check(); err != nil {
		t.Fatal(err)
	}
}

// newMagazine is the form that registers a magazine, with its logo.
type newMagazine struct {
	Name string  `json:"name"`
	Logo *string `json:"logo"`
}

func TestThePageThatRegistersATenantUploadsOutsideAnyTenant(t *testing.T) {
	registration := halogen.NewPage[newMagazine, editor]("Register magazine", func() auth.Ability[editor] { return editors() }).
		Form(func(m *newMagazine) *form.Form {
			return form.New(form.NewTextInput(&m.Name).Required(), form.NewFileUpload(&m.Logo).Disk("public").Directory("logos"))
		}).
		SubmitFunc(func(context.Context, *editor, newMagazine) (*halogen.Notification, error) { return nil, nil })
	panel := magazines().TenantRegistration(registration)
	renderer := halogentest.NewFixtureRenderer()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer, panel.Renderer(renderer)}}, laraveltest.FakeDisk("local", "public"))
	member := client.ActingAs(&editor{ID: 1}).WithHeader("Accept", "application/json")

	response := member.Upload("/admin/uploads", url.Values{"page": {"register-magazine"}, "field": {"logo"}}, webtest.FakeImage("file", "logo.png", 64, 64)).AssertOK()
	if !strings.Contains(response.Body, `"token":`) {
		t.Errorf("the upload answered %s", response.Body)
	}
	member.Upload("/admin/uploads", url.Values{"page": {"register-magazine"}, "field": {"name"}}, webtest.FakeImage("file", "logo.png", 64, 64)).AssertNotFound()
	member.Upload("/admin/uploads", url.Values{"resource": {"articles"}, "field": {"title"}}, webtest.FakeImage("file", "logo.png", 64, 64)).AssertNotFound()
}

func TestATenantsRecordsAreQueriedUnderATenantAlone(t *testing.T) {
	owned := articles()
	panel := magazines().Resources(owned)
	if err := panel.Check(); err != nil {
		t.Fatal(err)
	}
	if _, err := owned.ScopedQuery(context.Background()); err == nil || err.Error() != "halogen: the articles resource's records belong to tenants, and the context is under none: query them under a tenant's request, or enter one with the panel's InTenant" {
		t.Errorf("outside a tenant, the query fails with %v", err)
	}
	ctx, err := panel.InTenant(context.Background(), &magazine{ID: 1, Slug: "forge", Name: "The Forge"})
	if err != nil {
		t.Fatal(err)
	}
	if _, err := owned.ScopedQuery(ctx); err != nil {
		t.Errorf("under a tenant, the query fails with %v", err)
	}
	if _, err := panel.InTenant(context.Background(), &article{ID: 1}); err == nil || err.Error() != "halogen: the admin panel's tenants are *halogen_test.magazine, not *halogen_test.article" {
		t.Errorf("a tenant of another model enters with %v", err)
	}
	if _, err := halogen.NewPanel("admin", editors()).InTenant(context.Background(), &magazine{ID: 1}); err == nil || err.Error() != "halogen: the admin panel has no tenants: name them with Tenant" {
		t.Errorf("a panel without tenants enters one with %v", err)
	}
}
