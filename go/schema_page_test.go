package halogen_test

import (
	"context"
	"fmt"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

type preferences struct {
	Theme string `json:"theme"`
}

func TestAPageTakesNoSlugOfAResourceOrOfThePanelsOwn(t *testing.T) {
	tags := halogen.NewResource[tag, user]().
		Policy(open[tag]()).
		Slug("tags").
		Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	page := func(title string) *halogen.Page[preferences, user] {
		return halogen.NewPage[preferences, user](title, everyone).
			Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })
	}

	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(tags).
		Pages(page("Tags"), page("Password"), page("Preferences"), page("Preferences")))
	for _, slug := range []string{"tags", "password", "preferences"} {
		if !strings.Contains(message, "the "+slug+" page's slug is taken") {
			t.Errorf("the boot doesn't refuse the %s page: %s", slug, message)
		}
	}
}

func TestAPageNeedsATitleAndAnAbility(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Pages(halogen.NewPage[preferences, user]("", everyone), halogen.NewPage[preferences, user]("Preferences", nil)))
	if !strings.Contains(message, "a schema page has no title") || !strings.Contains(message, "the preferences page has no access ability") {
		t.Errorf("the boot fails with %s", message)
	}
}

// greeting is the data of a page whose message fills in from its name.
type greeting struct {
	Name    string `json:"name"`
	Message string `json:"message"`
}

// greet fills the greeting's message in from the name it greets.
func greet(p *greeting) func(ctx context.Context, state *form.State) error {
	return func(_ context.Context, state *form.State) error {
		if name, ok := state.Get(&p.Name); ok {
			state.Set(&p.Message, "Hello, "+name)
		}
		return nil
	}
}

// shout is a form action of the greeting that shouts its message.
type shout struct{}

func (shout) Definition(d *action.Definition[greeting, struct{}]) *action.Definition[greeting, struct{}] {
	return d.Label("Shout")
}

func (shout) Authorize(context.Context, *staffer, *greeting) error { return nil }

func (shout) Handle(_ context.Context, state *form.State, p *greeting, _ *staffer) (*action.Result, error) {
	message, _ := state.Get(&p.Message)
	state.Set(&p.Message, strings.ToUpper(message))

	return nil, nil
}

// wave is a header action of the greetings page.
type wave struct{ waves *int }

func (wave) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Wave")
}

func (wave) Authorize(context.Context, *staffer) error { return nil }

func (w wave) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	*w.waves++

	return action.Success("Waved."), nil
}

// greetingsClient returns a browser of the user who on a panel with the
// greetings page, which only the user 7 submits.
func greetingsClient(t *testing.T, waves *int) func(who staffer) *webtest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[greeting, staffer]("Greetings", everyone).
		Form(func(p *greeting) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).AfterStateUpdated(greet(p)),
				form.NewTextInput(&p.Message).SuffixAction(action.NewFormAction(shout{})),
			)
		}).
		SubmitFunc(func(context.Context, *staffer, greeting) (*halogen.Notification, error) { return nil, nil }).
		SubmitFor(func() auth.Ability[staffer] {
			return func(_ context.Context, u *staffer) error {
				if u.ID != 7 {
					return auth.Deny("Only the page's owner greets.")
				}
				return nil
			}
		}).
		HeadingFunc(func(u *staffer, _ *greeting) string { return fmt.Sprintf("Greetings of user %d", u.ID) }).
		SubheadingFunc(func(*staffer, *greeting) string { return "Since the start of the month" }).
		SubmitLabelFunc(func(*staffer, *greeting) string { return "Greet" }).
		HeaderActions(action.NewPageAction(wave{waves})).
		HeaderWidgets(widgets.New(sent{})).
		FooterWidgets(widgets.New(received{}))
	panel := halogen.NewPanel("admin", everyone).Renderer(renderer).Pages(page)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})

	return func(who staffer) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &who) })
	}
}

// sent and received are the greetings page's widgets.
type (
	sent     struct{}
	received struct{}
)

func (sent) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Sent", 12)), nil
}

func (received) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(widgets.NewStat("Received", 9)), nil
}

func TestAPageHasItsUsersHeadingItsActionsAndItsWidgets(t *testing.T) {
	waves := 0
	as := greetingsClient(t, &waves)
	page := as(staffer{ID: 7}).Get("/admin/greetings")
	halogentest.ReadFormPage(t, page)
	page.AssertOK().
		AssertInertia("Halogen/Pages/Show").
		AssertProp("page.title", "Greetings of user 7").
		AssertProp("page.subheading", "Since the start of the month").
		AssertProp("page.submitLabel", "Greet").
		AssertProp("page.headerActions.0.name", "wave").
		AssertProp("actionStates", map[string]any{"wave": map[string]any{}}).
		AssertProp("formActions", map[string]any{"shout": map[string]any{}}).
		AssertProp("headerWidgets.0.name", "sent").
		AssertProp("footerWidgets.0.name", "received")
	halogentest.AssertPageActionEnabled(t, page, "wave")
	halogentest.AssertPageActionHidden(t, page, "archive")
	// A user who may open the page but not submit it sees the form
	// read-only, whose actions run none.
	as(staffer{ID: 8}).Get("/admin/greetings").AssertOK().AssertProp("formActions", map[string]any{})

	as(staffer{ID: 8}).WithoutRedirects().WithHeader("Referer", "/admin/greetings").
		PostJSON("/admin/greetings/actions/wave", map[string]any{}).
		AssertRedirect("/admin/greetings")
	if waves != 1 {
		t.Errorf("the page waved %d times", waves)
	}
	as(staffer{ID: 7}).PostJSON("/admin/greetings/actions/archive", map[string]any{}).AssertNotFound()
}

func TestALiveFieldOfThePagesFormFillsAnother(t *testing.T) {
	as := greetingsClient(t, new(int))
	change := func(field string) map[string]any {
		return map[string]any{"field": field, "state": map[string]any{"name": "Ada", "message": nil}}
	}
	as(staffer{ID: 7}).PostJSON("/admin/greetings/form-state", change("name")).AssertOK().
		AssertJSONPath("state.message", "Hello, Ada")
	// A field without AfterStateUpdated changes nothing on the server.
	as(staffer{ID: 7}).PostJSON("/admin/greetings/form-state", change("message")).AssertNotFound()
	// A user who may open the page but not submit it changes none of it.
	as(staffer{ID: 8}).PostJSON("/admin/greetings/form-state", change("name")).AssertForbidden()
}

func TestAFormActionOfThePagesFormRunsOnItsState(t *testing.T) {
	as := greetingsClient(t, new(int))
	run := map[string]any{"state": map[string]any{"name": "Ada", "message": "Hello, Ada"}}
	as(staffer{ID: 7}).PostJSON("/admin/greetings/form-actions/shout", run).AssertOK().
		AssertJSONPath("state.message", "HELLO, ADA")
	as(staffer{ID: 7}).PostJSON("/admin/greetings/form-actions/whisper", run).AssertNotFound()
	as(staffer{ID: 8}).PostJSON("/admin/greetings/form-actions/shout", run).AssertForbidden()
}

func TestAReadOnlyPageRefusesWhatSendsItsState(t *testing.T) {
	page := halogen.NewPage[greeting, staffer]("Greetings", func() auth.Ability[staffer] {
		return func(context.Context, *staffer) error { return nil }
	}).Form(func(p *greeting) *form.Form {
		return form.New(
			form.NewTextInput(&p.Name).AfterStateUpdated(greet(p)),
			form.NewTextInput(&p.Message).SuffixAction(action.NewFormAction(shout{})),
		)
	})
	renderer := halogentest.NewFixtureRenderer()
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Pages(page),
		renderer,
	}})
	if err == nil {
		t.Fatal("the application started")
	}
	for _, want := range []string{
		"halogen: the greetings page: its read-only form can't run the form actions shout: only a resource's create and edit forms and the form of a schema page that submits run them",
		"halogen: the greetings page: its read-only form can't run the AfterStateUpdated of name: only the forms of a resource and of a schema page that submits send their state",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%v", want, err)
		}
	}
}

// overview is the data of a read-only page whose entries show what its
// mount reads.
type overview struct {
	Visits int `json:"visits"`
}

func TestAReadOnlyPagesEntriesShowWhatItsMountReads(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	page := halogen.NewPage[overview, staffer]("Overview", func() auth.Ability[staffer] {
		return func(context.Context, *staffer) error { return nil }
	}).
		Form(func(o *overview) *form.Form {
			return form.New(infolist.NewTextEntry(&o.Visits))
		}).
		MountFunc(func(context.Context, *staffer) (*overview, error) { return &overview{Visits: 3}, nil })
	cluster := halogen.NewCluster("Website").NavigationGroup("Administration")
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Pages(page.Cluster(cluster))
	if cluster.GroupLabel().Key() != "Administration" {
		t.Errorf("the cluster's group is %q", cluster.GroupLabel().Key())
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	client.ActingAs(&staffer{ID: 1}).Get("/admin/website/overview").AssertOK().
		AssertProp("record.visits", float64(3))
}
