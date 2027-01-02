package halogen_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/assistant"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

func expectRefusals(t *testing.T, panel *halogen.Panel[user], wants ...string) {
	t.Helper()
	message := boot(t, panel)
	for _, want := range wants {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAnAbilityThatIsNilStopsTheBoot(t *testing.T) {
	var unset func() auth.Ability[user]
	var unsetOnRecord ability.Record[user, post]
	greeted := func(g *greeting) *form.Form { return form.New(form.NewTextInput(&g.Name)) }
	posts := panels.NewResource[post]().Policy(open[post]()).
		Form(func(p *post) *form.Form {
			return form.New(
				form.NewSection("Text").VisibleFor(unset).EditableFor(unset),
				form.NewTextInput(&p.Title).VisibleFor(unset).EditableFor(unset),
				form.NewTabs().Tab(form.NewTab("Notes").VisibleFor(unset)),
			)
		}).
		Infolist(func(p *post) *infolist.Infolist {
			return infolist.New(infolist.NewTextEntry(&p.Title).VisibleFor(unset))
		}).
		Table(func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title).VisibleFor(unset)).ReadOnlyFor(unset)
		}).
		RecordActions(action.NewURLAction[post]("Open").
			URLFunc(func(context.Context, *post) (string, error) { return "/", nil }).VisibleFor(unset)).
		IndexHeaderActions(action.NewResourceURLAction("Pending").
			URLFunc(func(context.Context, *user) (string, error) { return "/", nil }).VisibleFor(unset)).
		RecordSubNavigation(panels.NewSubNavigation[post]().
			Page(panels.NewRecordPage[greeting, post]("Welcome").Form(greeted).VisibleFor(unsetOnRecord).SubmitFor(unsetOnRecord)))
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(posts).
		Pages(halogen.NewPage[greeting]("Greeting", everyone).Form(greeted).SubmitFor(unset).ModerateDiscussionFor(unset)).
		Dashboards(panels.NewDashboard[struct{}]("desk").Title("Desk").VisibleFor(unset).
			Widgets(widgets.New(tally{}).VisibleFor(unset))).
		NavigationItems(navigation.NewItem("Docs").URL("/docs").VisibleFor(unset)).
		UserMenuItems(navigation.NewMenuItem("Billing").URL("/billing").VisibleFor(unset)).
		RenderHooks(panels.NewRenderHook(schema.RenderHookBodyEnd, "Notice").Props(1).VisibleFor(unset)).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().App(accounts.NewAppAuthentication()).RequiredFor(unset)).
		Assistant(assistant.New().VisibleFor(unset).ShareScreensFor(unset))
	const refused = " has a nil ability: give it a policy's function, or remove it"
	expectRefusals(t, halogen.NewPanel("admin", unset), "the admin panel has no access ability")
	expectRefusals(t, panel,
		"the title field's VisibleFor"+refused,
		"the title field's EditableFor"+refused,
		`"Text" section's VisibleFor`+refused,
		`"Text" section's EditableFor`+refused,
		`"Notes" tab's VisibleFor`+refused,
		"the title entry's VisibleFor"+refused,
		"the title column's VisibleFor"+refused,
		"the table's ReadOnlyFor"+refused,
		"the open action's VisibleFor"+refused,
		"the pending action's VisibleFor"+refused,
		`its record page "Welcome"'s VisibleFor`+refused,
		`its record page "Welcome"'s SubmitFor`+refused,
		"the greeting page's SubmitFor"+refused,
		"the greeting page's ModerateDiscussionFor"+refused,
		"its VisibleFor"+refused,
		"widget's VisibleFor"+refused,
		"the Docs navigation item's VisibleFor"+refused,
		"the Billing user menu item's VisibleFor"+refused,
		"render hook "+string(schema.RenderHookBodyEnd)+"'s VisibleFor"+refused,
		"multi-factor authentication's RequiredFor"+refused,
		"its assistant's VisibleFor"+refused,
		"its assistant's ShareScreensFor"+refused,
	)
}

func TestANilScopeOrQueryFuncStopsTheBoot(t *testing.T) {
	const refused = " has a nil function: give it one that narrows the query, or remove it"
	listed := func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }
	panel := func(resources ...halogen.PanelResource[user]) *halogen.Panel[user] {
		return halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(resources...)
	}
	var narrow func(ctx context.Context, query *model.Builder[shelf], user *user) (*model.Builder[shelf], error)
	var scope func(query *model.Builder[plaque]) *model.Builder[plaque]
	plaques := panels.NewResource[plaque]().Policy(open[plaque]()).
		Form(func(p *plaque) *form.Form {
			return form.New(form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, &p.Shelf.Name).QueryFunc(narrow))
		}).
		Table(func(p *plaque) *table.Table {
			return table.New(table.NewTextColumn(&p.Label)).
				Tabs(table.NewTab("brass").Scope(scope)).
				Filters(table.NewRelationshipSelectFilter(&p.Shelf, &p.Shelf.Name).QueryFunc(narrow), table.NewQueryFilter("mine").Scope(scope))
		})
	lent := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Lent }).
		RecordTitleAttribute(func(b *book) *string { return &b.Title }).
		Table(listed).
		HeaderActions(action.NewAttachAction().QueryFunc[book, user](nil))
	for name, declared := range map[string]struct {
		panel *halogen.Panel[user]
		wants []string
	}{
		"a resource": {panel(books().QueryFunc(nil)), []string{"its QueryFunc" + refused}},
		"a lens":     {panel(books().Lenses(panels.NewLens[book]("unread").Table(listed).Scope(nil))), []string{"its Scope" + refused}},
		"options":    {panel(plaques, shelves()), []string{"the select's QueryFunc" + refused, "the filter's QueryFunc" + refused}},
		"a list":     {panel(plaques, shelves()), []string{"the brass tab's Scope" + refused, "the mine filter's Scope" + refused}},
		"a picker":   {panel(books(), shelves().RelationManagers(lent)), []string{"its QueryFunc" + refused}},
	} {
		t.Run(name, func(t *testing.T) { expectRefusals(t, declared.panel, declared.wants...) })
	}
}
