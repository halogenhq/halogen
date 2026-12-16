package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/table"
)

type stamp struct {
	Carrier string `json:"carrier"`
	Number  string `json:"number"`
}

func stampFields(in *stamp) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.Carrier).Required().AfterStateUpdated(func(_ context.Context, state *form.State) error {
			carrier, _ := state.Get(&in.Carrier)
			state.Set(&in.Number, carrier+"-1")
			return nil
		}),
		form.NewTextInput(&in.Number).Required(),
	}
}

func stampDefinition[M any](d *action.Definition[M, stamp]) *action.Definition[M, stamp] {
	return d.Name("stamp").Schema(stampFields)
}

// Each runs for the first member of the staff alone.
func stamps(_ context.Context, user *staffer) error {
	if user.ID != 1 {
		return auth.Deny("Only the post room stamps.")
	}

	return nil
}

type stampClipping struct{ ran *int }

func (stampClipping) Definition(d *action.Definition[clipping, stamp]) *action.Definition[clipping, stamp] {
	return stampDefinition(d)
}

func (stampClipping) Authorize(ctx context.Context, user *staffer, _ *clipping) error {
	return stamps(ctx, user)
}

func (s stampClipping) Handle(context.Context, *clipping, *staffer, stamp) (*action.Result, error) {
	*s.ran++
	return nil, nil
}

type stampInstead struct{ ran *int }

func (stampInstead) Definition(d *action.Definition[clipping, stamp]) *action.Definition[clipping, stamp] {
	return d.Name("instead").Schema(stampFields)
}

func (stampInstead) Authorize(ctx context.Context, user *staffer, _ *clipping) error {
	return stamps(ctx, user)
}

func (s stampInstead) Handle(context.Context, *clipping, *staffer, stamp) (*action.Result, error) {
	*s.ran++
	return nil, nil
}

func (stampInstead) Fill(_ *clipping, _ *staffer, parent stamp) stamp { return parent }

type stampSelected struct{ ran *int }

func (stampSelected) Definition(d *action.Definition[clipping, stamp]) *action.Definition[clipping, stamp] {
	return stampDefinition(d)
}

func (stampSelected) Authorize(ctx context.Context, user *staffer, _ *clipping) error {
	return stamps(ctx, user)
}

func (s stampSelected) Handle(context.Context, *clipping, *staffer, stamp) error {
	*s.ran++
	return nil
}

type stampAll struct{ ran *int }

func (stampAll) Definition(d *action.Definition[struct{}, stamp]) *action.Definition[struct{}, stamp] {
	return stampDefinition(d)
}

func (stampAll) Authorize(ctx context.Context, user *staffer) error { return stamps(ctx, user) }

func (s stampAll) Handle(context.Context, *staffer, stamp) (*action.Result, error) {
	*s.ran++
	return nil, nil
}

func TestALiveFieldOfEveryActionsModalAnswersAsItsRunIsAuthorized(t *testing.T) {
	ran := 0
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	policy := clippingPolicy()
	policy.ViewAny = func() auth.Ability[staffer] { return stamps }
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}}}, versions: map[string]string{}}
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).Policy(policy).WithoutCreatePage().WithoutViewPage().EditHeaderActions().
			RecordActions(action.NewRecordAction(stampClipping{&ran}).ExtraFooterAction(stampInstead{&ran})).
			ToolbarActions(action.NewBulkAction(stampSelected{&ran})).
			IndexHeaderActions(action.NewResourceAction(stampAll{&ran}))).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("desk").Title("Desk").HeaderActions(action.NewPageAction(stampAll{&ran}))).
		Pages(halogen.NewPage[greeting]("Greetings", everyone).
			Form(func(p *greeting) *form.Form { return form.New(form.NewTextInput(&p.Name)) }).
			HeaderActions(action.NewPageAction(stampAll{&ran}))).
		UserMenuItems(navigation.NewActionMenuItem(action.NewUserMenuAction(stampAll{&ran})))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	member, other := client.ActingAs(&staffer{ID: 1}).Client, client.ActingAs(&staffer{ID: 2}).Client
	// The page that opens a modal starts the session, whose cookies a first request gets.
	member.Get("/admin/greetings").AssertOK()

	for _, url := range []string{
		"/admin/clippings/hanoi.png/actions/stamp",
		"/admin/clippings/hanoi.png/actions/stamp.instead",
		"/admin/clippings/actions/stamp",
		"/admin/clippings/bulk-actions/stamp",
		"/admin/desk/actions/stamp",
		"/admin/greetings/actions/stamp",
		"/admin/user-menu/actions/stamp",
	} {
		// The number is empty, which only a run or Precognition validates.
		change := func() *halogentest.FormState {
			return halogentest.ActionFormState(url, map[string]any{"number": ""}).Set("carrier", "VNP")
		}
		change().Send(t, member).AssertSet("number", "VNP-1").AssertNotSet("carrier").Response.AssertHeaderMissing("Set-Cookie")
		change().Send(t, other).Response.AssertForbidden()
		halogentest.ActionFormState(url, map[string]any{"carrier": "VNP"}).Set("number", "2").Send(t, member).Response.AssertNotFound()
	}
	if ran != 0 {
		t.Errorf("the changes ran the actions %d times", ran)
	}
	halogentest.ActionFormState("/admin/clippings/hanoi.png/actions/unknown", nil).Set("carrier", "VNP").Send(t, member).Response.AssertNotFound()
	member.PostJSON("/admin/clippings/actions/stamp/option-form", map[string]any{}).AssertNotFound()
	member.PostJSON("/admin/clippings/fields/note/form-state", map[string]any{"field": "note", "state": map[string]any{}}).AssertNotFound()
}

// A consignment goes to a city of its country.
type consignment struct {
	Name    string `json:"name"`
	Country string `json:"country"`
	City    string `json:"city"`
	Zone    string `json:"zone"`
}

type consignments struct{ rows []consignment }

func (*consignments) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (s *consignments) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[consignment], error) {
	return halogen.SourcePage[consignment]{Rows: s.rows, Total: new(len(s.rows))}, nil
}

func (s *consignments) Find(_ context.Context, key string, _ *staffer) (*consignment, error) {
	for i := range s.rows {
		if s.rows[i].Name == key {
			return &s.rows[i], nil
		}
	}

	return nil, nil
}

func (s *consignments) Update(ctx context.Context, key, _ string, _ *form.FormData[consignment], user *staffer) (halogen.Stored[consignment], error) {
	found, err := s.Find(ctx, key, user)

	return halogen.Stored[consignment]{Record: found}, err
}

type destination struct {
	Country string `json:"country"`
	City    string `json:"city"`
	Zone    string `json:"zone"`
}

type redirect struct{ went *[]string }

func (redirect) Definition(d *action.Definition[consignment, destination]) *action.Definition[consignment, destination] {
	return d.Schema(destinationFields).FillFunc(func(_ context.Context, p *consignment) (destination, error) {
		return destination{p.Country, p.City, p.Zone}, nil
	})
}

func destinationFields(in *destination) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.Country),
		form.NewSelect(&in.City).OptionsFunc(citiesOf, &in.Country),
		form.NewSelect(&in.Zone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels),
	}
}

func (redirect) Authorize(context.Context, *staffer, *consignment) error { return nil }

func (r redirect) Handle(_ context.Context, _ *consignment, _ *staffer, to destination) (*action.Result, error) {
	*r.went = append(*r.went, to.City)
	return nil, nil
}

func consignmentResource(store *consignments, fields func(p *consignment) []form.Component, actions ...action.Item) *halogen.StoreResource[consignment, staffer] {
	allowed := func(context.Context, *staffer) error { return nil }
	each := func(*consignment) auth.Ability[staffer] { return allowed }
	all := func() auth.Ability[staffer] { return allowed }

	return halogen.NewStoreResource[consignment, staffer](store, func(p *consignment) *string { return &p.Name }).
		Policy(halogen.Policy[consignment, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}).
		Form(func(p *consignment) *form.Form { return form.New(fields(p)...) }).
		Table(func(p *consignment) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }).
		WithoutCreatePage().WithoutViewPage().EditHeaderActions().RecordActions(actions...)
}

func TestARunChecksTheChoicesOfAModalsSelectsWhoseOptionsTheServerFinds(t *testing.T) {
	var went []string
	store := &consignments{rows: []consignment{{Name: "books", Country: "vn", City: "han", Zone: "Asia/Ho_Chi_Minh"}}}
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(
		consignmentResource(store, func(p *consignment) []form.Component {
			return []form.Component{
				form.NewTextInput(&p.Country),
				form.NewSelect(&p.City).OptionsFunc(citiesOf, &p.Country),
				form.NewSelect(&p.Zone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels),
			}
		}, action.NewRecordAction(redirect{&went})),
	)
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})
	to := func(country, city, zone string) map[string]any {
		return map[string]any{"country": country, "city": city, "zone": zone}
	}
	run := "/admin/consignments/books/actions/redirect"

	member.GetJSON("/admin/consignments/books/action-modal?action=redirect").AssertOK().AssertJSONPath("fill.city", "han")
	member.PostJSON(run, to("jp", "han", "Moon/Base")).
		AssertInvalidMessage("city", "The selected city is invalid.").
		AssertInvalidMessage("zone", "The selected zone is invalid.")
	member.WithPrecognition().WithHeader("Precognition-Validate-Only", "city").PostJSON(run, to("jp", "han", "Moon/Base")).
		AssertInvalidMessage("city", "The selected city is invalid.").
		AssertValid("zone")
	if len(went) != 0 {
		t.Fatalf("a refused choice ran: %v", went)
	}
	member.PostJSON(run, to("jp", "kyo", "Europe/Berlin"))
	if len(went) != 1 || went[0] != "kyo" {
		t.Errorf("the runs went to %v", went)
	}
}

type redirectAll struct{}

func (redirectAll) Definition(d *action.Definition[struct{}, destination]) *action.Definition[struct{}, destination] {
	return d.Schema(destinationFields)
}

func (redirectAll) Authorize(context.Context, *staffer) error { return nil }

func (redirectAll) Handle(context.Context, *staffer, destination) (*action.Result, error) {
	return nil, nil
}

func TestAPanelRefusesAModalsSelectWhoseOptionsNothingAnswers(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	var went []string
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		// Its city follows no country.
		Resources(consignmentResource(&consignments{}, func(p *consignment) []form.Component {
			return []form.Component{form.NewTextInput(&p.Country), form.NewTextInput(&p.City), form.NewSelect(&p.Zone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels)}
		}, action.NewRecordAction(redirect{&went}))).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("desk").Title("Desk").HeaderActions(action.NewPageAction(redirectAll{}))).
		UserMenuItems(navigation.NewActionMenuItem(action.NewUserMenuAction(redirectAll{})))

	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("the application started")
	}
	for _, want := range []string{
		"halogen: the admin panel's consignments resource: its form has no select of the same path and parents as the redirect action's city, and a modal asks the form's for the options that the server finds: add it to the form, or list the choices with Options",
		"the redirect-all action can't show the select city, whose options the server finds: a page has no form that answers for it: list the choices with Options",
		"the redirect-all action can't show the select city, whose options the server finds: the user menu has no form that answers for it: list the choices with Options",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, err)
		}
	}
}
