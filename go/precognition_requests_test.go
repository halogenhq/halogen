package halogen_test

import (
	"context"
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type stop struct {
	Place string `json:"place"`
}

type trip struct {
	Name     string          `json:"name"`
	Guide    string          `json:"guide"`
	Country  string          `json:"country"`
	City     string          `json:"city"`
	Stops    db.JSON[[]stop] `json:"stops"`
	Language string          `json:"language"`
}

type trips struct{ created *[]trip }

func (trips) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (s trips) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[trip], error) {
	return halogen.SourcePage[trip]{Rows: *s.created, Total: new(len(*s.created))}, nil
}

func (s trips) Create(_ context.Context, _ *form.FormData[trip], _ *staffer) (*trip, error) {
	*s.created = append(*s.created, trip{Name: "created"})

	return &trip{Name: "created"}, nil
}

func citiesOf(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	if parents[0] == "vn" {
		return []schema.SelectOption{form.Option("han", "Ha Noi"), form.Option("hue", "Hue")}, nil
	}

	return []schema.SelectOption{form.Option("kyo", "Kyoto")}, nil
}

func tripForm(p *trip) *form.Form {
	return form.New(form.NewWizard().
		Step(form.NewStep("Who").
			Schema(form.NewTextInput(&p.Name).Required(), form.NewTextInput(&p.Guide).Required()).
			AfterValidation(func(_ context.Context, state *form.State) error {
				state.Set(&p.Language, "vi")
				return nil
			})).
		Step(form.NewStep("Where").Schema(
			form.NewSelect(&p.Country).Options(form.Option("vn", "Vietnam"), form.Option("jp", "Japan")).Required(),
			form.NewSelect(&p.City).OptionsFunc(citiesOf, &p.Country).Required(),
			form.NewRepeater(&p.Stops).Schema(func(s *stop) []form.Component {
				return []form.Component{form.NewTextInput(&s.Place).Required()}
			}),
			form.NewTextInput(&p.Language),
		)))
}

func openTrips(t *testing.T) (*laraveltest.Client, *[]trip) {
	t.Helper()
	created := &[]trip{}
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", allowed).Renderer(renderer).Resources(
		halogen.NewStoreResource[trip, staffer](trips{created}, func(p *trip) *string { return &p.Name }).
			Policy(halogen.Policy[trip, staffer]{ViewAny: allowed, Create: allowed}).
			WithoutViewPage().
			WithoutEditPage().
			RecordActions().
			Form(tripForm).
			Table(func(p *trip) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }),
	)

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}), created
}

func asStaffer(client *laraveltest.Client) *webtest.Client {
	return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })
}

// validateOnly sends the request of a field that the user leaves, or of a wizard's step.
func validateOnly(browser *webtest.Client, fields string, input map[string]any) *webtest.Response {
	return browser.WithPrecognition().WithHeader("Precognition-Validate-Only", fields).PostJSON("/admin/trips", input)
}

func TestAStepIsRefusedForAnItemThatIsInvalid(t *testing.T) {
	client, created := openTrips(t)
	browser := asStaffer(client)
	where := map[string]any{"country": "vn", "city": "han", "stops": []any{map[string]any{"place": "Old Quarter"}, map[string]any{"place": ""}}}

	validateOnly(browser, "country,city,stops,language", where).
		AssertUnprocessable().
		AssertHeader("Precognition", "true").
		AssertHeaderMissing("Precognition-Success").
		AssertInvalidMessage("stops.1.place", "The place field is required.")
	where["stops"] = []any{map[string]any{"place": "Old Quarter"}}
	validateOnly(browser, "country,city,stops,language", where).AssertSuccessfulPrecognition()
	if len(*created) > 0 {
		t.Errorf("the checks created %v", *created)
	}
}

func TestADependentOptionOfAnotherParentIsRefusedAsTheUserLeavesIt(t *testing.T) {
	client, _ := openTrips(t)
	browser := asStaffer(client)

	validateOnly(browser, "city", map[string]any{"country": "vn", "city": "kyo"}).
		AssertUnprocessable().
		AssertInvalidMessage("city", "The selected city is invalid.")
	validateOnly(browser, "city", map[string]any{"country": "vn", "city": "hue"}).AssertSuccessfulPrecognition()
}

func TestAValidStepSendsWhatItsHookSets(t *testing.T) {
	client, _ := openTrips(t)
	browser := asStaffer(client)

	validateOnly(browser, "name,guide", map[string]any{"name": "Hue by boat", "guide": ""}).
		AssertUnprocessable().
		AssertHeaderMissing("Halogen-Form-State")
	validateOnly(browser, "name,guide", map[string]any{"name": "Hue by boat", "guide": "Lan"}).
		AssertSuccessfulPrecognition().
		AssertHeader("Halogen-Form-State", "%7B%22state%22%3A%7B%22language%22%3A%22vi%22%7D%7D")
	validateOnly(browser, "name", map[string]any{"name": "Hue by boat"}).
		AssertSuccessfulPrecognition().
		AssertHeaderMissing("Halogen-Form-State")
}

func TestAPrecognitionRequestWritesNoCookie(t *testing.T) {
	client, _ := openTrips(t)
	browser := asStaffer(client)

	setsNoCookie(t, validateOnly(browser, "name", map[string]any{"name": "Hue by boat"}).AssertSuccessfulPrecognition())
	setsNoCookie(t, validateOnly(browser, "name", map[string]any{"name": ""}).AssertUnprocessable())
	browser.Get("/admin/trips").AssertOK()
	setsNoCookie(t, validateOnly(browser, "name", map[string]any{"name": "Hue by boat"}).AssertSuccessfulPrecognition())
}

func TestAnEndedSessionRefusesAPrecognitionRequest(t *testing.T) {
	client, _ := openTrips(t)

	refused := validateOnly(client.Client.NewBrowser(), "name", map[string]any{"name": "Hue by boat"}).
		AssertUnauthorized().
		AssertHeader("Precognition", "true").
		AssertExactJSON(map[string]string{"message": "Unauthenticated."})
	setsNoCookie(t, refused)
}

func TestAPanelAnswersSixtyPrecognitionRequestsAMinute(t *testing.T) {
	client, _ := openTrips(t)
	browser := asStaffer(client)

	for range 60 {
		validateOnly(browser, "name", map[string]any{"name": "Hue by boat"}).AssertSuccessfulPrecognition()
	}
	validateOnly(browser, "name", map[string]any{"name": "Hue by boat"}).
		AssertTooManyRequests().
		AssertHeader("Precognition", "true").
		AssertHeaderMissing("Precognition-Success")
	browser.PostJSON("/admin/trips", map[string]any{"name": ""}).AssertUnprocessable()
}

func TestARouteThatNoHandlerValidatesForRefusesPrecognition(t *testing.T) {
	n := openNotebook(t, 0)

	refused := n.browser.WithPrecognition().PostJSON("/admin/notes/two", nil)
	refused.AssertStatus(http.StatusBadRequest)
	setsNoCookie(t, refused)
	n.browser.Get("/admin/notes").AssertExactJSON([]string{"one"})
}

func TestAHostsFormRouteValidatesOnceItIsPrecognitive(t *testing.T) {
	saved := 0
	type preferences struct {
		Language string `json:"language"`
	}
	client := openHeld(t, heldPage{}, func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] {
		return panel.AuthenticatedRoutes(func(route *routing.Router) {
			route.Put("/preferences", func(r *web.Request) *web.Response {
				var input preferences
				if err := r.ValidateInto(&input, rule.Field(&input.Language, rule.Required)); err != nil {
					return web.Fail(err)
				}
				saved++
				return web.NoContent()
			}).Precognitive()
		})
	})
	browser := asStaffer(client)

	browser.WithPrecognition().PutJSON("/admin/preferences", map[string]any{"language": "vi"}).AssertSuccessfulPrecognition()
	browser.WithPrecognition().PutJSON("/admin/preferences", map[string]any{"language": ""}).AssertUnprocessable()
	if saved != 0 {
		t.Errorf("the checks saved %d times", saved)
	}
}
