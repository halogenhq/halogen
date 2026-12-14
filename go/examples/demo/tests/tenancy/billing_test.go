package tenancy

import (
	"context"
	"strconv"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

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

// subscriptions bills the titles at a portal, and confirms The Forge alone.
type subscriptions struct{}

func (subscriptions) Billing(_ *web.Request, publication *models.Publication) *web.Response {
	return web.Redirect("https://billing.example.com/portal/" + publication.Slug)
}

func (subscriptions) IsSubscribed(_ context.Context, publication *models.Publication) (bool, error) {
	return publication.Slug == "forge", nil
}

// styleGuide is the fixture panel's page that stays open without a
// subscription.
type styleGuide struct{}

// billedDesk returns the fixture panel, which requires a subscription but
// of its sections and its style guide.
func billedDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("press", policies.ViewPanel()).Renderer(react.New()).
		Tenant[models.Publication]().
		TenantBillingProvider(subscriptions{}).
		RequiresTenantSubscription().
		Resources(admin.Tags(), admin.Categories().WithoutTenantSubscription()).
		Pages(
			halogen.NewPage[masthead, models.User]("Masthead", policies.ViewPanel).
				Form(func(*masthead) *form.Form { return form.New() }),
			halogen.NewPage[styleGuide, models.User]("Style guide", policies.ViewPanel).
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
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	editor.Get("/press/forge/tags").AssertOK()
	editor.Get("/press/forge/masthead").AssertOK().
		AssertProp("panel.tenant.menu.billing.label", "Billing").
		AssertProp("panel.tenant.menu.billing.icon", "credit-card").
		AssertProp("panel.tenant.menu.billing.url", "http://example.com/press/forge/billing")
}

func TestAnUnsubscribedTitlesVisitGoesToItsBillingWithAToast(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	version := versionOf(t, editor.Get("/press/forge/masthead").AssertOK())

	editor.WithoutRedirects().WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).Get("/press/anvil/tags").
		AssertStatus(303).
		AssertRedirect("/press/anvil/billing")
	halogentest.AssertNotified(t, editor.Get("/press/forge/masthead").AssertOK(), schema.StatusWarning, "The Anvil has no active subscription.")
	for _, path := range []string{"/press/anvil", "/press/anvil/masthead", "/press/anvil/tags/create"} {
		editor.WithoutRedirects().Get(path).AssertRedirect("/press/anvil/billing")
	}
}

func TestAResourceOrAPageThatNeedsNoSubscriptionStaysOpen(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	editor.Get("/press/anvil/categories").AssertOK()
	editor.Get("/press/anvil/style-guide").AssertOK()
	editor.WithoutRedirects().Get("/press/anvil/tags").AssertRedirect("/press/anvil/billing")
}

func TestAnUnsubscribedTitlesWriteRunsNothing(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	ctx := client.Context()
	anvil := title(t, ctx, "anvil")
	tag := create(t, ctx, &models.Tag{PublicationID: anvil.ID, Name: "Soldering", Handle: "soldering"})
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	update := "/press/anvil/tags/" + strconv.FormatInt(tag.ID, 10)
	name := func() string {
		stored, err := model.Find[models.Tag](ctx, tag.ID)
		if err != nil {
			t.Fatal(err)
		}
		return stored.Name
	}

	editor.From("/press/anvil/tags").WithoutRedirects().PatchBody(update, "application/json", []byte(`{"name":"Reflow","handle":"reflow"}`)).
		AssertStatus(303).
		AssertRedirect("/press/anvil/billing")
	editor.WithHeader("Accept", "application/json").PatchJSON(update, map[string]any{"name": "Reflow", "handle": "reflow"}).
		AssertPaymentRequired()
	if got := name(); got != "Soldering" {
		t.Errorf("an unsubscribed title's write renamed the tag %q", got)
	}
}

func TestTheBillingPageAndTheLogoutStayOpen(t *testing.T) {
	client := tests.New(t, withPanel(billedDesk()))
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").WithoutRedirects()
	version := versionOf(t, editor.Get("/press/forge/masthead").AssertOK())

	editor.Get("/press/anvil/billing").AssertRedirect("https://billing.example.com/portal/anvil")
	editor.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).Get("/press/anvil/billing").
		AssertConflict().
		AssertHeader("X-Inertia-Location", "https://billing.example.com/portal/anvil")
	editor.PostJSON("/press/logout", map[string]any{}).AssertFound()
}

// eventsDesk returns a fixture panel that requires a subscription but of
// its meetups, whose agenda follows the panel. The meetups' venue select
// needs the venues, and their map the asset module's components.
func eventsDesk() *halogen.Panel[models.User] {
	renderer := react.New()
	meetups := admin.Meetups().WithoutTenantSubscription()

	return halogen.NewPanel("press", policies.ViewPanel()).Renderer(renderer).
		Tenant[models.Publication]().
		TenantBillingProvider(subscriptions{}).
		RequiresTenantSubscription().
		Resources(meetups, admin.AgendaItems(meetups), admin.Venues()).
		AssetModules(halogen.NewAssetModule(renderer, "/build/halogen-extensions/extensions.js").
			Components("MapPicker", "LocationColumn", "LocationEntry"))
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
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor").WithoutRedirects()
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
