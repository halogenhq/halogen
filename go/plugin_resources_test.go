package halogen_test

import (
	"context"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// pinClipping, syncClippings and archiveClipping are the panel-wide actions of a plugin of these
// tests, which records what it ran on.
type pinClipping struct{ ran *[]string }

func (pinClipping) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Name("pin").Icon("pin")
}

func (p pinClipping) Handle(_ context.Context, _ *staffer, resource, key string, _ struct{}) (*action.Result, error) {
	*p.ran = append(*p.ran, "pin "+resource+"/"+key)
	return action.Success("Pinned."), nil
}

type syncClippings struct{ ran *[]string }

func (syncClippings) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Name("sync")
}

func (s syncClippings) Handle(_ context.Context, _ *staffer, resource string, _ struct{}) (*action.Result, error) {
	*s.ran = append(*s.ran, "sync "+resource)
	return nil, nil
}

type archiveClipping struct{ ran *[]string }

func (archiveClipping) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Name("archive")
}

func (a archiveClipping) Handle(_ context.Context, _ *staffer, _, key string, _ struct{}) error {
	*a.ran = append(*a.ran, "archive "+key)
	return nil
}

func TestAPanelAddsActionsAndColumnsToEveryResourceUnderItsPolicy(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png"}, {Name: "hue.png"}}},
		versions:  map[string]string{},
	}
	policy := clippingPolicy()
	policy.Update = func(c *clipping) auth.Ability[staffer] {
		return func(context.Context, *staffer) error { return auth.Allow(c.Name != "hue.png") }
	}
	var ran []string
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		Resources(clippingResource(store).Policy(policy).WithoutViewPage().WithoutCreatePage().RecordActions(action.NewEditAction()).ToolbarActions().EditHeaderActions()).
		ResourcesFunc(func(_ halogen.PanelResource[staffer], additions *halogen.ResourceAdditions[staffer]) *halogen.ResourceAdditions[staffer] {
			return additions.
				AddRecordAction(action.NewPanelRecordAction[staffer](pinClipping{&ran})).
				AddHeaderAction(action.NewPanelResourceAction[staffer](syncClippings{&ran})).
				AddBulkAction(action.NewPanelBulkAction[staffer](archiveClipping{&ran})).
				AddColumn(halogen.NewPanelColumn("pins", func(_ context.Context, slug string, keys []string, _ *staffer) (map[string]any, error) {
					return map[string]any{keys[0]: slug + ":" + keys[0]}, nil
				}).Label("Pins").Toggleable())
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	editor := client.ActingAs(&staffer{ID: 1})

	page := editor.Get("/admin/clippings").AssertOK().
		AssertProp("records.data.0.pins", "clippings:hanoi.png").
		AssertProp("headerActions.0.name", "sync")
	columns := page.Prop[[]map[string]any]("resource.table.columns")
	if last := columns[len(columns)-1]; last["name"] != "pins" || last["label"] != "Pins" || last["toggleable"] != true {
		t.Errorf("the added column is %v", last)
	}
	states := page.Prop[map[string]map[string]any]("recordActions")
	if _, ok := states["hanoi.png"]["pin"]; !ok {
		t.Errorf("hanoi.png's row has no pin: %v", states)
	}
	if _, ok := states["hue.png"]["pin"]; ok {
		t.Errorf("hue.png's row has a pin that its policy denies: %v", states)
	}
	if bulk := page.Prop[map[string][]string]("bulkActions"); !slices.Contains(bulk["hanoi.png"], "archive") || slices.Contains(bulk["hue.png"], "archive") {
		t.Errorf("the bulk actions are %v", bulk)
	}

	halogentest.CallAction(editor.Client, "/admin/clippings/hanoi.png", "pin", nil).AssertOK()
	halogentest.CallAction(editor.Client, "/admin/clippings/hue.png", "pin", nil).AssertForbidden()
	halogentest.CallResourceAction(editor.Client, "/admin/clippings", "sync", nil).AssertOK()
	halogentest.CallBulkAction(editor.Client, "/admin/clippings", "archive", []string{"hanoi.png", "hue.png"}, nil).AssertOK()
	if want := []string{"pin clippings/hanoi.png", "sync clippings", "archive hanoi.png"}; !slices.Equal(ran, want) {
		t.Errorf("the actions ran %v, want %v", ran, want)
	}
}

func TestAPanelRefusesAdditionsThatTakeAResourcesOwnNames(t *testing.T) {
	var ran []string
	err := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Resources(clippingResource(editableClippings{versions: map[string]string{}}).WithoutViewPage().WithoutCreatePage().RecordActions(action.NewEditAction()).ToolbarActions().EditHeaderActions()).
		ResourcesFunc(func(_ halogen.PanelResource[staffer], additions *halogen.ResourceAdditions[staffer]) *halogen.ResourceAdditions[staffer] {
			return additions.AddRecordAction(action.NewPanelRecordAction[staffer](pinClipping{&ran}).Ability(schema.RecordAbilityView)).
				AddRecordAction(action.NewRecordAction(star{})).
				AddColumn(halogen.NewPanelColumn("name", func(context.Context, string, []string, *staffer) (map[string]any, error) { return nil, nil }))
		}).Check()
	for _, want := range []string{
		"halogen: the admin panel's ResourcesFunc on its clippings resource: the star action isn't one of a panel's: add an action.NewPanelResourceAction, NewPanelRecordAction or NewPanelBulkAction",
		"it adds the name column, whose name the resource's own columns or another addition use",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
}

// featureClipping words its trigger on each record, which a panel-wide
// action has none of.
type featureClipping struct{ pinClipping }

func (featureClipping) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Name("feature").LabelFunc(func(*struct{}) string { return "Feature" })
}

// countedSync reads its badge for each request, which only a resource's
// own action on no record does.
type countedSync struct{ syncClippings }

func (countedSync) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Name("counted-sync").CountBadgeFunc(func(context.Context, *staffer) (*schema.NavigationBadge, error) {
		return &schema.NavigationBadge{Label: "3"}, nil
	})
}

func TestAPanelRefusesAPanelWideActionThatReadsARecordOrARequestForItsTrigger(t *testing.T) {
	var ran []string
	err := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Resources(clippingResource(editableClippings{versions: map[string]string{}}).WithoutViewPage().WithoutCreatePage().RecordActions(action.NewEditAction()).ToolbarActions().EditHeaderActions()).
		ResourcesFunc(func(_ halogen.PanelResource[staffer], additions *halogen.ResourceAdditions[staffer]) *halogen.ResourceAdditions[staffer] {
			return additions.AddRecordAction(action.NewPanelRecordAction[staffer](featureClipping{pinClipping{&ran}})).
				AddHeaderAction(action.NewPanelResourceAction[staffer](countedSync{syncClippings{&ran}}))
		}).Check()
	for _, want := range []string{
		"the panel's record action feature runs on any model, so it has no one record for LabelFunc, IconFunc, ColorFunc or BadgeFunc: give it a Label, an Icon, a Color or a CountBadge",
		"the panel's header action counted-sync can't read its badge for each request with CountBadgeFunc",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
}
