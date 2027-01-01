package halogen_test

import (
	"context"
	"errors"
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
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

type preferences struct {
	Theme string `json:"theme"`
}

func TestAPageTakesNoSlugOfAResourceOrOfThePanelsOwn(t *testing.T) {
	tags := panels.NewResource[tag]().
		Policy(open[tag]()).
		Slug("tags").
		Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	page := func(title string) *halogen.Page[preferences, user] {
		return halogen.NewPage[preferences](title, everyone).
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
		Pages(halogen.NewPage[preferences]("", everyone), halogen.NewPage[preferences, user, string, func() auth.Ability[user]]("Preferences", nil)))
	if !strings.Contains(message, "a schema page has no title") || !strings.Contains(message, "the preferences page has no access ability") {
		t.Errorf("the boot fails with %s", message)
	}
}

type greeting struct {
	Name    string `json:"name"`
	Message string `json:"message"`
}

func greet(p *greeting) func(ctx context.Context, state *form.State) error {
	return func(_ context.Context, state *form.State) error {
		if name, ok := state.Get(&p.Name); ok {
			state.Set(&p.Message, "Hello, "+name)
		}
		return nil
	}
}

type shout struct{}

func (shout) Definition(d *action.Definition[greeting, struct{}]) *action.Definition[greeting, struct{}] {
	return d.Label("Shout")
}

func (shout) Authorize(context.Context, *staffer, *greeting) error { return nil }

func (shout) Handle(_ context.Context, state *form.State, p *greeting, _ *staffer, _ struct{}) (*action.Result, error) {
	message, _ := state.Get(&p.Message)
	state.Set(&p.Message, strings.ToUpper(message))

	return nil, nil
}

type signature struct {
	Name string `json:"name"`
}

type sign struct{}

func (sign) Definition(d *action.Definition[greeting, signature]) *action.Definition[greeting, signature] {
	return d.Label("Sign").Schema(func(in *signature) []form.Component {
		return []form.Component{form.NewTextInput(&in.Name).Required()}
	})
}

func (sign) Authorize(context.Context, *staffer, *greeting) error { return nil }

func (sign) Handle(_ context.Context, state *form.State, p *greeting, _ *staffer, by signature) (*action.Result, error) {
	message, _ := state.Get(&p.Message)
	state.Set(&p.Message, message+" From "+by.Name)

	return nil, nil
}

type wave struct{ waves *int }

func (wave) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Wave")
}

func (wave) Authorize(context.Context, *staffer) error { return nil }

func (w wave) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	*w.waves++

	return action.Success("Waved."), nil
}

// Only the user 7 submits the page.
func greetingsClient(t *testing.T, waves *int) func(who staffer) *webtest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[greeting]("Greetings", everyone).
		Form(func(p *greeting) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).AfterStateUpdated(greet(p)),
				form.NewTextInput(&p.Message).SuffixAction(action.NewFormAction(shout{})).HintAction(action.NewFormAction(sign{})),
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
		HeadingFunc(func(_ context.Context, u *staffer, _ *greeting) string {
			return fmt.Sprintf("Greetings of user %d", u.ID)
		}).
		SubheadingFunc(func(context.Context, *staffer, *greeting) string { return "Since the start of the month" }).
		SubmitLabelFunc(func(context.Context, *staffer, *greeting) string { return "Greet" }).
		HeaderActions(action.NewPageAction(wave{waves})).
		HeaderWidgets(widgets.New(sent{})).
		FooterWidgets(widgets.New(received{}))
	panel := halogen.NewPanel("admin", everyone).Renderer(renderer).Pages(page)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	return func(who staffer) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &who) })
	}
}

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
		AssertProp("formActions", map[string]any{"shout": map[string]any{}, "sign": map[string]any{}}).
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

// A page lists a resource's records in a table widget, which only the user 7
// may list: the user 8 opens the page without it.
func TestAPagesTableWidgetShowsToAUserWhoMayListItsResourceAlone(t *testing.T) {
	anyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	each := func(*tag) auth.Ability[staffer] { return anyone() }
	desk := func() auth.Ability[staffer] {
		return func(_ context.Context, u *staffer) error {
			if u.ID != 7 {
				return auth.Deny("Only the desk lists the tags.")
			}
			return nil
		}
	}
	tags := halogen.For[staffer]().NewResource[tag]().
		Policy(halogen.Policy[tag, staffer]{ViewAny: desk, Create: anyone, Update: each, Delete: each}).
		Slug("tags").
		Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	page := halogen.NewPage[preferences]("Desk", anyone).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) }).
		FooterWidgets(widgets.New(tagsTable{}))
	panel := halogen.NewPanel("admin", anyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(tags).
		Pages(page)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	as := func(who staffer) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &who) })
	}

	as(staffer{ID: 7}).Get("/admin/desk").AssertOK().AssertProp("footerWidgets.0.name", "tags-table")
	as(staffer{ID: 8}).Get("/admin/desk").
		AssertOK().
		AssertInertia("Halogen/Pages/Show").
		AssertProp("page.title", "Desk").
		AssertProp("footerWidgets", []any{})
}

type tagsTable struct{}

func (tagsTable) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.TableWidget[tag], error) {
	return widgets.NewTableWidget[tag](), nil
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

func TestAFormActionTakesWhatItsModalCollects(t *testing.T) {
	sign := func(input map[string]any) *webtest.Response {
		run := map[string]any{"state": map[string]any{"message": "Hello."}, "input": input}
		return greetingsClient(t, new(int))(staffer{ID: 7}).PostJSON("/admin/greetings/form-actions/sign", run)
	}
	sign(map[string]any{"name": "Ada"}).AssertOK().AssertJSONPath("state.message", "Hello. From Ada")
	sign(map[string]any{"name": ""}).AssertUnprocessable().AssertJSONPath("errors.name.0", "The name field is required.")
}

func TestAReadOnlyPageRefusesWhatSendsItsState(t *testing.T) {
	page := halogen.NewPage[greeting]("Greetings", func() auth.Ability[staffer] {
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
		"halogen: the greetings page: its read-only form can't run the AfterStateUpdated of name: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%v", want, err)
		}
	}
}

// greetInSteps names whom to greet, whose message the next step opens with.
func greetInSteps(p *greeting) *form.Form {
	return form.New(form.NewWizard().
		Step(form.NewStep("Who").Schema(form.NewTextInput(&p.Name).Required()).AfterValidation(greet(p))).
		Step(form.NewStep("What").Schema(form.NewTextInput(&p.Message).Required())))
}

func TestAPagesStepRunsItsAfterValidationWhereThePageSubmits(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	submitted := 0
	page := halogen.NewPage[greeting]("Greetings", everyone).Form(greetInSteps).
		SubmitFunc(func(context.Context, *staffer, greeting) (*halogen.Notification, error) {
			submitted++
			return nil, nil
		}).
		SubmitFor(func() auth.Ability[staffer] {
			return func(_ context.Context, u *staffer) error { return auth.Allow(u.ID == 7) }
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page)}})
	next := func(id int64, fields, name string) *webtest.Response {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) }).
			WithPrecognition().WithHeader("Precognition-Validate-Only", fields).
			PatchJSON("/admin/greetings", map[string]any{"name": name, "message": ""})
	}

	next(7, "name", " Ada ").AssertSuccessfulPrecognition().
		AssertHeader("Halogen-Form-State", "%7B%22state%22%3A%7B%22message%22%3A%22Hello%2C%20Ada%22%7D%7D")
	next(7, "name", "").AssertUnprocessable().AssertHeaderMissing("Halogen-Form-State")
	next(7, "message", "Ada").AssertUnprocessable().AssertHeaderMissing("Halogen-Form-State")
	next(8, "name", "Ada").AssertForbidden().AssertHeaderMissing("Halogen-Form-State")
	if submitted != 0 {
		t.Errorf("a step's check submitted the page %d times", submitted)
	}
}

func TestAStepsAfterValidationFailsTheBootOfAPageThatSendsNoStep(t *testing.T) {
	panels := halogen.For[staffer]()
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	saved := panels.NewRecordPage[greeting, clipping]("Welcome").Form(greetInSteps).
		SubmitFunc(func(context.Context, *staffer, *clipping, greeting) (*halogen.Notification, error) { return nil, nil })
	resource := clippingResource(editableClippings{versions: map[string]string{}}).
		WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
		RecordSubNavigation(panels.NewSubNavigation[clipping]().Edit().Page(saved))
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(resource).
			Pages(halogen.NewPage[greeting]("Greetings", everyone).Form(greetInSteps)),
	}})
	if err == nil {
		t.Fatal("the application started")
	}
	const refused = `the "Who" step can't run its AfterValidation: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, run it`
	for _, place := range []string{"halogen: the greetings page's form: ", "its welcome record page's form: "} {
		at := strings.Index(err.Error(), place)
		if line, _, _ := strings.Cut(err.Error()[max(at, 0):], "\n"); at < 0 || !strings.HasSuffix(line, refused) {
			t.Errorf("the boot error doesn't say %q of %q:\n%v", refused, place, err)
		}
	}
}

type gatewaySettings struct {
	Name string `json:"name"`
	Key  string `json:"key"`
}

func TestAPagesSaveTellsTheFieldsThatItChangedWithoutTheirSecrets(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[gatewaySettings]("Gateway", everyone).
		Form(func(s *gatewaySettings) *form.Form {
			return form.New(form.NewTextInput(&s.Name), form.NewTextInput(&s.Key).Password())
		}).
		MountFunc(func(context.Context, *staffer) (*gatewaySettings, error) {
			return &gatewaySettings{Name: "The Forge"}, nil
		}).
		SubmitFunc(func(context.Context, *staffer, gatewaySettings) (*halogen.Notification, error) { return nil, nil })
	var saves []halogen.PageSaved
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page)},
		Listeners: []laravel.Listener{laravel.Listen(func(_ context.Context, e halogen.PageSaved) error {
			saves = append(saves, e)
			return nil
		})},
	})
	save := func(name, key string) {
		client.Client.NewBrowser().
			WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) }).
			WithoutRedirects().PatchJSON("/admin/gateway", map[string]any{"name": name, "key": key}).AssertRedirect("/admin/gateway")
	}

	save("The Forge", "")
	if len(saves) != 0 {
		t.Fatalf("a save that changes nothing tells %+v", saves)
	}
	save("The Anvil", "sk-live-1")
	if len(saves) != 1 || saves[0].Page != "gateway" || saves[0].Actor != "7" || len(saves[0].Changes) != 2 {
		t.Fatalf("the save tells %+v", saves)
	}
	if name, _ := saves[0].Change("name"); string(name.Old) != `"The Forge"` || string(name.New) != `"The Anvil"` {
		t.Errorf("the name changes from %s to %s", name.Old, name.New)
	}
	if key, _ := saves[0].Change("key"); string(key.Old) != "null" || string(key.New) != `"[redacted]"` {
		t.Errorf("the key changes from %s to %s", key.Old, key.New)
	}
}

func TestAPagesSaveThatCantReadItsDataToastsAndGoesBack(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	saved := false
	page := halogen.NewPage[gatewaySettings]("Gateway", everyone).
		Form(func(s *gatewaySettings) *form.Form { return form.New(form.NewTextInput(&s.Name)) }).
		MountFunc(func(context.Context, *staffer) (*gatewaySettings, error) {
			return nil, errors.New("the settings have no tenant to read")
		}).
		SubmitFunc(func(context.Context, *staffer, gatewaySettings) (*halogen.Notification, error) {
			saved = true
			return nil, nil
		})
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page)},
	})
	browser := client.Client.NewBrowser().
		WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) })

	browser.WithoutRedirects().From("/admin/gateway").PatchJSON("/admin/gateway", map[string]any{"name": "The Anvil"}).
		AssertRedirect("/admin/gateway")
	// The page can't open either, so the next page that opens shows the toast.
	halogentest.AssertNotified(t, browser.Get("/admin").AssertOK(), schema.StatusDanger, "Something went wrong, so nothing was saved. Try again.")
	if saved {
		t.Error("the page saved what it couldn't read")
	}
}

type emailChange struct {
	Email           string `json:"email"`
	CurrentPassword string `json:"current_password"`
}

func TestAPageChecksNoCurrentPasswordThatItsFormDoesntSubmit(t *testing.T) {
	page := halogen.NewPage[emailChange]("Email", letIn[colleague]).
		Form(func(c *emailChange) *form.Form {
			return form.New(
				form.NewTextInput(&c.Email),
				form.NewTextInput(&c.CurrentPassword).Password().CurrentPassword().VisibleWhen(form.Field(&c.Email).Filled()),
			)
		}).
		SubmitFunc(func(context.Context, *colleague, emailChange) (*halogen.Notification, error) { return nil, nil })
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{halogen.NewPanel("admin", letIn[colleague]).Renderer(halogentest.NewFixtureRenderer()).Pages(page)}})
	save := func(email string) *webtest.Response {
		return client.Client.NewBrowser().
			WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, newColleague(7, "ana")) }).
			WithoutRedirects().PatchJSON("/admin/email", map[string]any{"email": email, "current_password": "wrong"})
	}

	save("ana@example.com").AssertUnprocessable().AssertInvalid("current_password")
	save("").AssertRedirect("/admin/email")
}

func TestAPagesVersionNeedsASave(t *testing.T) {
	version := func(context.Context, *user) (string, error) { return "1", nil }
	readOnly := halogen.NewPage[gatewaySettings]("Gateway", everyone).VersionFunc(version)

	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(readOnly))
	if want := "halogen: the gateway page has no SubmitFunc, so it has no save to check: remove its VersionFunc"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPagesFormRefusesAUniqueRule(t *testing.T) {
	page := halogen.NewPage[preferences]("Preferences", everyone).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme).Unique()) }).
		SubmitFunc(func(context.Context, *user, preferences) (*halogen.Notification, error) { return nil, nil })

	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page))
	if want := "halogen: the preferences page: its form can't have the unique rule of theme, which needs a table: name the column that it checks, as in UniqueIn(func(p *models.Product) *string { return &p.SKU }), or with UniqueInWhere in place of UniqueWhere"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestARecordPageRefusesWhatSendsItsStateAndAUniqueRule(t *testing.T) {
	panels := halogen.For[staffer]()
	page := func(title string) *halogen.RecordPage[greeting, clipping, staffer] {
		return panels.NewRecordPage[greeting, clipping](title).
			Form(func(p *greeting) *form.Form {
				return form.New(
					form.NewTextInput(&p.Name).Unique().AfterStateUpdated(greet(p)),
					form.NewTextInput(&p.Message).SuffixAction(action.NewFormAction(shout{})),
				)
			})
	}
	saved := page("Welcome").SubmitFunc(func(context.Context, *staffer, *clipping, greeting) (*halogen.Notification, error) { return nil, nil })
	resource := clippingResource(editableClippings{versions: map[string]string{}}).
		WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
		RecordSubNavigation(panels.NewSubNavigation[clipping]().Edit().Page(page("Greeting")).Page(saved))
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Resources(resource)

	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("the application started")
	}
	for _, want := range []string{
		"its greeting record page: its form can't have the unique rule of name, which needs a table",
		"its greeting record page: its read-only form can't run the form actions shout: only a resource's create and edit forms and the form of a schema page that submits run them",
		"its greeting record page: its read-only form can't run the AfterStateUpdated of name: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state",
		"its welcome record page: its form can't have the unique rule of name, which needs a table",
		"its welcome record page: its form can't run the form actions shout: only a resource's create and edit forms and the form of a schema page that submits run them",
		"its welcome record page: its form can't run the AfterStateUpdated of name: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%v", want, err)
		}
	}
	if repeated := "resource: halogen: "; strings.Contains(err.Error(), repeated) {
		t.Errorf("the boot error says %q:\n%v", repeated, err)
	}
}

type overview struct {
	Visits int `json:"visits"`
}

func TestAReadOnlyPagesEntriesShowWhatItsMountReads(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	page := halogen.NewPage[overview]("Overview", func() auth.Ability[staffer] {
		return func(context.Context, *staffer) error { return nil }
	}).
		Form(func(o *overview) *form.Form {
			return form.New(infolist.NewTextEntry(&o.Visits))
		}).
		MountFunc(func(context.Context, *staffer) (*overview, error) { return &overview{Visits: 3}, nil })
	cluster := halogen.NewCluster("Website").NavigationGroup("Administration")
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Pages(page.Cluster(cluster))
	if cluster.GroupLabel().English() != "Administration" {
		t.Errorf("the cluster's group is %q", cluster.GroupLabel().English())
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	client.ActingAs(&staffer{ID: 1}).Get("/admin/website/overview").AssertOK().
		AssertProp("record.visits", float64(3))
}

// The entry shows a column beside the field that writes it, and has no ability of its own in a form.
func TestAPagesEntryGoesByTheAbilityOfTheFieldBesideIt(t *testing.T) {
	page := halogen.NewPage[greeting]("Greetings", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Form(func(p *greeting) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name),
				form.NewTextInput(&p.Message).VisibleFor(firstStaffer),
				infolist.NewTextEntry(&p.Message).URLFunc(func(_ context.Context, _ *greeting) (string, error) { return "/messages", nil }),
			)
		}).
		MountFunc(func(context.Context, *staffer) (*greeting, error) {
			return &greeting{Name: "Lan", Message: "Hello"}, nil
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Pages(page)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.ActingAs(&staffer{ID: 1}).Get("/admin/greetings").AssertOK().
		AssertProp("record.message", "Hello").
		AssertProp("entryUrls.message", "/messages")
	client.ActingAs(&staffer{ID: 2}).Get("/admin/greetings").AssertOK().
		AssertProp("record", map[string]any{"name": "Lan"}).
		AssertProp("entryUrls", map[string]any{})
}
