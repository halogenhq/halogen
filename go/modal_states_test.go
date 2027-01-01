package halogen_test

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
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
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(stampAll{&ran})))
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

func (redirect) Authorize(ctx context.Context, user *staffer, _ *consignment) error {
	return stamps(ctx, user)
}

func (r redirect) Handle(_ context.Context, _ *consignment, _ *staffer, to destination) (*action.Result, error) {
	*r.went = append(*r.went, to.City)
	return nil, nil
}

// The form has none of the selects that its actions' modals do.
func consignmentResource(store *consignments, actions ...action.Item) *halogen.StoreResource[consignment, staffer] {
	allowed := func(context.Context, *staffer) error { return nil }
	each := func(*consignment) auth.Ability[staffer] { return allowed }
	all := func() auth.Ability[staffer] { return allowed }

	return halogen.NewStoreResource[consignment, staffer](store, func(p *consignment) *string { return &p.Name }).
		Policy(halogen.Policy[consignment, staffer]{ViewAny: func() auth.Ability[staffer] { return stamps }, Create: all, Update: each, Delete: each}).
		Form(func(p *consignment) *form.Form { return form.New(form.NewTextInput(&p.Country)) }).
		Table(func(p *consignment) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }).
		WithoutCreatePage().EditHeaderActions().RecordActions(actions...)
}

func TestARunChecksTheChoicesOfAModalsSelectsWhoseOptionsTheServerFinds(t *testing.T) {
	var went []string
	store := &consignments{rows: []consignment{{Name: "books", Country: "vn", City: "han", Zone: "Asia/Ho_Chi_Minh"}}}
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(consignmentResource(store, action.NewRecordAction(redirect{&went})))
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

func (redirectAll) Authorize(ctx context.Context, user *staffer) error { return stamps(ctx, user) }

func (redirectAll) Handle(context.Context, *staffer, destination) (*action.Result, error) {
	return nil, nil
}

type redirectSelected struct{}

func (redirectSelected) Definition(d *action.Definition[consignment, destination]) *action.Definition[consignment, destination] {
	return d.Schema(destinationFields)
}

func (redirectSelected) Authorize(ctx context.Context, user *staffer, _ *consignment) error {
	return stamps(ctx, user)
}

func (redirectSelected) Handle(context.Context, *consignment, *staffer, destination) error {
	return nil
}

func TestASelectOfEveryActionsModalAndOfARecordPageAnswersItsOptionsAsItsFormIsAuthorized(t *testing.T) {
	var went []string
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	customs := halogen.For[staffer]().NewRecordPage[destination, consignment]("Customs").
		Form(func(d *destination) *form.Form { return form.New(destinationFields(d)...) }).
		SubmitFunc(func(context.Context, *staffer, *consignment, destination) (*halogen.Notification, error) {
			return nil, nil
		}).
		VisibleFor(func(*consignment) auth.Ability[staffer] { return stamps })
	resource := consignmentResource(&consignments{rows: []consignment{{Name: "books"}}}, action.NewRecordAction(redirect{&went})).
		ToolbarActions(action.NewBulkAction(redirectSelected{})).
		IndexHeaderActions(action.NewResourceAction(redirectAll{})).
		RecordSubNavigation(halogen.For[staffer]().NewSubNavigation[consignment]().Edit().Page(customs))
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(resource).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("desk").Title("Desk").HeaderActions(action.NewPageAction(redirectAll{}))).
		Pages(halogen.NewPage[greeting]("Greetings", everyone).
			Form(func(p *greeting) *form.Form { return form.New(form.NewTextInput(&p.Name)) }).
			HeaderActions(action.NewPageAction(redirectAll{}))).
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(redirectAll{})))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	member, other := client.ActingAs(&staffer{ID: 1}).Client, client.ActingAs(&staffer{ID: 2}).Client
	// The page that opens a modal starts the session, whose cookies a first request gets.
	member.Get("/admin/greetings").AssertOK()

	for _, url := range []string{
		"/admin/consignments/books/actions/redirect",
		"/admin/consignments/actions/redirect-all",
		"/admin/consignments/bulk-actions/redirect-selected",
		// A record page's route has the shape of the two before it.
		"/admin/consignments/books/customs",
		"/admin/desk/actions/redirect-all",
		"/admin/greetings/actions/redirect-all",
		"/admin/user-menu/actions/redirect-all",
	} {
		member.GetJSON(url+"/fields/city/options?parent=vn").AssertOK().
			AssertJSONPath("0.value", "han").AssertJSONPath("1.value", "hue").
			AssertHeaderMissing("Set-Cookie")
		member.GetJSON(url+"/fields/zone/options?search=Berlin").AssertOK().AssertJSONPath("0.value", "Europe/Berlin")
		member.GetJSON(url + "/fields/country/options").AssertNotFound()
		member.GetJSON(url + "/fields/unknown/options").AssertNotFound()
		other.GetJSON(url + "/fields/zone/options").AssertForbidden()
	}
	for _, url := range []string{
		"/admin/consignments/books/actions/unknown",
		"/admin/consignments/pens/actions/redirect",
		"/admin/consignments/actions/unknown",
		"/admin/consignments/bulk-actions/unknown",
		"/admin/consignments/books/unknown",
		"/admin/consignments/pens/customs",
		"/admin/desk/actions/unknown",
		"/admin/user-menu/actions/unknown",
	} {
		member.GetJSON(url + "/fields/zone/options").AssertNotFound()
	}

	nowhere := map[string]any{"country": "jp", "city": "han", "zone": "Moon/Base"}
	for _, url := range []string{
		"/admin/consignments/actions/redirect-all",
		"/admin/desk/actions/redirect-all",
		"/admin/greetings/actions/redirect-all",
		"/admin/user-menu/actions/redirect-all",
	} {
		member.PostJSON(url, nowhere).
			AssertInvalidMessage("city", "The selected city is invalid.").
			AssertInvalidMessage("zone", "The selected zone is invalid.")
	}
}

func TestAnExportsDialogAsksForItsOptionsUnderItsListOrItsLens(t *testing.T) {
	unused := func() *halogen.Lens[tag, staffer] {
		return halogen.For[staffer]().NewLens[tag]("unused").
			Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	}
	stamped := lister("stamped", admin).Lenses(unused()).Export(func(p *tag) *export.Exporter {
		return export.New(export.NewColumn(&p.Name)).Options(stampFields)
	})
	redirected := lister("redirected", admin).Lenses(unused()).Export(func(p *tag) *export.Exporter {
		return export.New(export.NewColumn(&p.Name)).Options(destinationFields)
	})
	plain := lister("plain", anyone).Lenses(unused()).Export(func(p *tag) *export.Exporter {
		return export.New(export.NewColumn(&p.Name))
	})
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", everyone).
			Renderer(halogentest.NewFixtureRenderer()).
			Resources(stamped, redirected, plain).
			Pages(halogen.NewPage[greeting]("Greetings", everyone).
				Form(func(p *greeting) *form.Form { return form.New(form.NewTextInput(&p.Name)) })),
	}})
	member, other := client.ActingAs(&staffer{ID: 1}).Client, client.ActingAs(&staffer{ID: 2}).Client
	// The page that opens a dialog starts the session, whose cookies a first request gets.
	member.Get("/admin/greetings").AssertOK()

	for _, list := range []string{"", "/lenses/unused"} {
		change := func(slug string) *halogentest.FormState {
			return halogentest.ActionFormState("/admin/"+slug+list+"/exports", map[string]any{"number": ""}).Set("carrier", "VNP")
		}
		change("stamped").Send(t, member).AssertSet("number", "VNP-1").Response.AssertHeaderMissing("Set-Cookie")
		change("stamped").Send(t, other).Response.AssertForbidden()
		change("plain").Send(t, member).Response.AssertNotFound()

		member.GetJSON("/admin/redirected"+list+"/exports/fields/city/options?parent=vn").AssertOK().
			AssertJSONPath("0.value", "han").AssertJSONPath("1.value", "hue")
		other.GetJSON("/admin/redirected" + list + "/exports/fields/city/options?parent=vn").AssertForbidden()
	}
}

type dispatch struct{}

func (dispatch) Definition(d *action.Definition[consignment, destination]) *action.Definition[consignment, destination] {
	return d.Schema(func(in *destination) []form.Component {
		return []form.Component{form.NewSelect(&in.Zone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels).
			DefaultFunc(func(context.Context) (string, error) { return "Asia/Ho_Chi_Minh", nil })}
	})
}

func (dispatch) Authorize(ctx context.Context, user *staffer, _ *consignment) error {
	return stamps(ctx, user)
}

func (dispatch) Handle(context.Context, *consignment, *staffer, destination) (*action.Result, error) {
	return nil, nil
}

func TestAnActionsModalNamesTheChoiceThatItsSelectStartsWith(t *testing.T) {
	store := &consignments{rows: []consignment{{Name: "books"}}}
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(consignmentResource(store, action.NewRecordAction(dispatch{})))

	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).
		Get("/admin/consignments").AssertOK().
		AssertProp("resource.table.recordActions.0.name", "dispatch").
		AssertProp("resource.table.recordActions.0.schema.0.default", "Asia/Ho_Chi_Minh").
		AssertProp("resource.table.recordActions.0.optionLabels.zone", "Ho Chi Minh City")
}

func TestTheDialogsOfAnExportAndAnImportNameTheChoicesThatTheirOptionsStartWith(t *testing.T) {
	zone := func(in *tourStop) []form.Component {
		return []form.Component{form.NewSelect(&in.Timezone).SearchResultsFunc(searchZones).OptionLabelsFunc(zoneLabels).Default("Europe/Berlin")}
	}
	tags := lister("tags", anyone).
		Form(func(p *tag) *form.Form { return form.New(form.NewTextInput(&p.Name).Required()) }).
		Export(func(p *tag) *export.Exporter { return export.New(export.NewColumn(&p.Name)).Options(zone) }).
		Import(func(p *tag) *imports.Importer { return imports.New(imports.NewColumn(&p.Name)).Options(zone) }).
		IndexHeaderActions(action.NewImportAction(), action.NewExportAction())
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).DatabaseNotifications(&keptNotifications{}).Resources(tags)

	// The create page sends the list's schema too, and reads no record.
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).
		Get("/admin/tags/create").AssertOK().
		AssertProp("resource.table.exporter.optionLabels", map[string]any{"timezone": "Berlin"}).
		AssertProp("resource.table.importer.optionLabels", map[string]any{"timezone": "Berlin"})
}
