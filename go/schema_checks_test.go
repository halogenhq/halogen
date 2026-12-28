package halogen_test

import (
	"context"
	"regexp"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func colored(color schema.Color, icon schema.Icon) *halogen.Resource[book, user] {
	return panels.NewResource[book]().
		Policy(open[book]()).
		Table(func(b *book) *table.Table {
			return table.New(table.NewTextColumn(&b.Title).Color(color).Icon(icon))
		})
}

func TestAPanelRefusesAColorItDoesntRegisterAndAnIconItCantDraw(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Colors(halogen.NewColors().Register("teal", "#0d9488")).
		Resources(colored(schema.CustomColor("plum"), "not-a-lucide-icon")))
	for _, want := range []string{
		`the admin panel's books resource names the color plum, which the panel doesn't register: add it to the panel's colors, as NewColors().Register("plum", "#0d9488")`,
		`the admin panel's books resource names the icon "not-a-lucide-icon", which isn't one of Lucide ` + schema.LucideVersion + `'s`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}

	message = boot(t, halogen.NewPanel("admin", everyone).Resources(colored("custom:Plum", "custom:Shop Mark")))
	for _, want := range []string{
		`the admin panel's books resource names the color custom:Plum, whose name isn't in kebab case: name it with schema.CustomColor`,
		`the admin panel's books resource names the custom icon "Shop Mark", whose name isn't in kebab case: name it with schema.CustomIcon`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesAnIconItCantDrawBesideAFieldsHint(t *testing.T) {
	books := panels.NewResource[book]().
		Policy(open[book]()).
		Form(func(b *book) *form.Form {
			return form.New(form.NewTextInput(&b.Title).HintIcon("not-a-lucide-icon"))
		}).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(books))
	if want := `the admin panel's books resource names the icon "not-a-lucide-icon", which isn't one of Lucide ` + schema.LucideVersion + `'s`; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesANavigationIconItCantDraw(t *testing.T) {
	books := colored(schema.ColorPrimary, schema.IconBookOpen).
		NavigationIcon("no-such-book").
		NavigationActiveIcon("no-such-open-book").
		Cluster(halogen.NewCluster("Shelf").NavigationIcon("no-such-shelf"))
	message := boot(t, halogen.NewPanel("admin", everyone).
		Resources(books).
		Pages(halogen.NewPage[preferences]("Preferences", everyone).NavigationIcon("no-such-sliders")).
		Dashboards(panels.NewDashboard[struct{}]("desk").NavigationIcon("no-such-desk")))
	for _, want := range []string{
		`the admin panel's shelf/books resource names the icon "no-such-book", which isn't one of Lucide`,
		`the admin panel's shelf/books resource names the icon "no-such-open-book"`,
		`the admin panel's shelf cluster names the icon "no-such-shelf"`,
		`preferences page names the icon "no-such-sliders"`,
		`names the icon "no-such-desk"`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}

	err := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		CustomPages(halogen.NewCustomPage(tallyPage{new(int)}).NavigationIcon("no-such-tally")).
		Check()
	if want := `the admin panel's tally page names the icon "no-such-tally"`; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q: %v", want, err)
	}
}

func TestAPanelDrawsItsRegisteredColorsLucidesIconsAndCustomOnes(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Colors(halogen.NewColors().Register("teal", "#0d9488")).
		Icons(map[schema.IconAlias]schema.Icon{schema.IconAliasDashboardNavigationItem: schema.CustomIcon("shop-mark")}).
		Resources(colored(schema.CustomColor("teal"), schema.IconBookOpen)))
	for _, refused := range []string{"names the color", "names the icon", "names the custom icon"} {
		if strings.Contains(message, refused) {
			t.Errorf("the boot error %s:\n%s", refused, message)
		}
	}
}

// Its picker offers the shelves that it shows on.
type plaque struct {
	ID      int64  `json:"id"`
	ShelfID int64  `json:"shelf_id"`
	Shelf   *shelf `json:"shelf,omitzero" model:"belongs_to"`
	Label   string `json:"label"`
}

type blank struct{}

func (blank) Definition(d *action.Definition[book, photo]) *action.Definition[book, photo] {
	return d.Label(" ").Schema(func(in *photo) []form.Component {
		return []form.Component{form.NewTextInput(&in.Path).Label(" ")}
	})
}

func (blank) Authorize(context.Context, *user, *book) error { return nil }

func (blank) Handle(context.Context, *book, *user, photo) (*action.Result, error) {
	return nil, nil
}

func TestAPanelRefusesAnActionWithoutALabel(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(books().RecordActions(action.NewRecordAction(blank{}))))
	if want := `the admin panel's books resource has an empty label on the action blank's modal's path (TextInput), the action blank: give each a label, as in Label("Publish")`; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesASelectOfRecordsThatItHasNoResourceOf(t *testing.T) {
	plaques := panels.NewResource[plaque]().
		Policy(open[plaque]()).
		Form(func(p *plaque) *form.Form {
			return form.New(form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, &p.Shelf.Name))
		}).
		Table(func(p *plaque) *table.Table { return table.New(table.NewTextColumn(&p.Label)) })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(plaques))
	if want := "the admin panel's plaques resource: its shelf_id field relates to halogen_test.shelf, which the panel has no resource of: take it out, run `laravel make:halogen-resource shelf` and put it back beside that resource, whose query scope and policy bound the records it offers and writes"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if message := boot(t, halogen.NewPanel("admin", everyone).Resources(plaques, shelves())); strings.Contains(message, "relates to") {
		t.Errorf("a select of records that the panel has a resource of fails:\n%s", message)
	}
}

func TestAPointerThroughARecordThatNoProbeHoldsIsAProblemAtItsLine(t *testing.T) {
	plaques := panels.NewResource[plaque]().
		Policy(open[plaque]()).
		Table(func(p *plaque) *table.Table { return table.New(table.NewTextColumn(&p.Shelf.Books[0].Title)) }).
		Infolist(func(p *plaque) *infolist.Infolist {
			return infolist.New(infolist.NewTextEntry(&p.Shelf.Books[0].Title))
		})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(plaques, shelves()))
	const want = `schema_checks_test.go:\d+: .*its (table|infolist): it reads a record that its probe doesn't hold`
	if found := regexp.MustCompile(want).FindAllString(message, -1); len(found) != 2 {
		t.Errorf("the boot error doesn't say %q twice:\n%s", want, message)
	}
}

func TestAPanelRefusesALinkToARecordThatNoPageOfItsShows(t *testing.T) {
	plaques := panels.NewResource[plaque]().
		Policy(open[plaque]()).
		Table(func(p *plaque) *table.Table {
			return table.New(table.NewTextColumn(&p.Shelf.Name).URLToRelated())
		})
	several := shelves().Table(func(s *shelf) *table.Table {
		return table.New(table.NewRelationshipTextColumn(&s.Books, func(b *book) *string { return &b.Title }).URLToRelated())
	})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(plaques))
	if want := "the admin panel's plaques resource: its shelf__name column can't link to its related record: the panel has no resource of halogen_test.shelf, or only one nested under a parent record"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if message := boot(t, halogen.NewPanel("admin", everyone).Resources(plaques, shelves())); strings.Contains(message, "can't link") {
		t.Errorf("a link to a record that the panel has a resource of fails:\n%s", message)
	}
	message = boot(t, halogen.NewPanel("admin", everyone).Resources(several, books()))
	if want := "the books__title column can't link to its related record: the books relationship relates several records"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAPeekAtARecordThatNoInfolistShows(t *testing.T) {
	peeking := func(build func(column *table.TextColumn) *table.TextColumn) *halogen.Resource[plaque, user] {
		return panels.NewResource[plaque]().Policy(open[plaque]()).Table(func(p *plaque) *table.Table {
			return table.New(build(table.NewTextColumn(&p.Shelf.Name)))
		})
	}
	whole := peeking((*table.TextColumn).Peek)
	named := peeking(func(column *table.TextColumn) *table.TextColumn {
		return column.PeekFunc(func(s *shelf) *infolist.Peek { return infolist.NewPeek(&s.Name).Named("dust") })
	})
	shown := shelves().Infolist(func(s *shelf) *infolist.Infolist { return infolist.New(infolist.NewTextEntry(&s.Name)) })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(whole, shelves()))
	if want := "the admin panel's plaques resource can't peek at the related record of shelf__name: the panel has no resource of halogen_test.shelf with an infolist"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if message := boot(t, halogen.NewPanel("admin", everyone).Resources(whole, shown)); strings.Contains(message, "can't peek") {
		t.Errorf("a peek at a record that an infolist shows fails:\n%s", message)
	}
	message = boot(t, halogen.NewPanel("admin", everyone).Resources(named, shown))
	if want := "can't peek at the related record of shelf__name: the infolist of the shelves resource has no entry of dust"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesARepeaterOfRecordsThatItHasNoResourceOf(t *testing.T) {
	stocked := shelves().Form(func(s *shelf) *form.Form {
		return form.New(form.NewHasManyRepeater(&s.Books).Schema(func(b *book) []form.Component {
			return []form.Component{form.NewTextInput(&b.Title)}
		}))
	})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(stocked))
	if want := "the admin panel's shelves resource: its books repeater writes the records of halogen_test.book, which the panel has no resource of: take it out, run `laravel make:halogen-resource book` and put it back beside that resource, whose policy decides who writes them"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if want := "its form's books repeater: an item could leave out title, whose column book requires"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if message := boot(t, halogen.NewPanel("admin", everyone).Resources(stocked, books())); strings.Contains(message, "has no resource of") {
		t.Errorf("a repeater of records that the panel has a resource of fails:\n%s", message)
	}
}

func TestAPanelRefusesACopyOfItemsThatNoRepeaterHoldsOrThatItLeavesOut(t *testing.T) {
	stocked := func(replicate *action.ReplicateAction, fields func(s *shelf) []form.Component) string {
		return boot(t, halogen.NewPanel("admin", everyone).Resources(books(), shelves().
			Form(func(s *shelf) *form.Form { return form.New(fields(s)...) }).
			RecordActions(replicate)))
	}
	named := func(s *shelf) []form.Component { return []form.Component{form.NewTextInput(&s.Name)} }
	held := func(s *shelf) []form.Component {
		return append(named(s), form.NewHasManyRepeater(&s.Books).Schema(func(b *book) []form.Component {
			return []form.Component{form.NewTextInput(&b.Title).Required()}
		}))
	}
	of := func(s *shelf) []any { return []any{&s.Books} }

	message := stocked(action.NewReplicateAction().CopiedItems(of), named)
	if want := "whose CopiedItems copies the items of books, which the create form has no repeater of: add one, or leave it out"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	message = stocked(action.NewReplicateAction().CopiedItems(of).ExcludedAttributes(of), held)
	if want := "which both copies books and leaves it out: name it in CopiedItems or in ExcludedAttributes"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if message := stocked(action.NewReplicateAction().CopiedItems(of), held); strings.Contains(message, "books") {
		t.Errorf("a copy of a repeater's items fails:\n%s", message)
	}
}

func TestAPanelRefusesASelectNarrowedForAnotherUserType(t *testing.T) {
	hung := func(p *plaque) *form.Form {
		return form.New(form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, &p.Shelf.Name).
			QueryFunc(func(_ context.Context, query *model.Builder[shelf], _ *staffer) (*model.Builder[shelf], error) {
				return query, nil
			}))
	}
	plaques := panels.NewResource[plaque]().
		Policy(open[plaque]()).
		Form(hung).
		Table(func(p *plaque) *table.Table { return table.New(table.NewTextColumn(&p.Label)) })
	page := halogen.NewPage[plaque]("Hang", everyone).Form(hung)
	recordPage := panels.NewRecordPage[plaque, book]("Hang").Form(hung)
	dashboard := panels.NewDashboard[plaque]("hung").Title("Hung").Filters(hung)
	panel := func(resources ...halogen.PanelResource[user]) *halogen.Panel[user] {
		return halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(append(resources, shelves())...)
	}

	for _, tc := range []struct {
		place string
		panel *halogen.Panel[user]
	}{
		{"", panel(plaques)},
		{"halogen: the hang page: ", panel().Pages(page)},
		{"its hang record page: ", panel(books().RecordSubNavigation(panels.NewSubNavigation[book]().Page(recordPage)))},
		{`halogen: the admin panel's dashboard at "/hung": `, panel().Dashboards(dashboard)},
	} {
		want := tc.place + "its shelf_id field's QueryFunc narrows the options for a *staffer, but the panel's users are user: write it over *user"
		if message := boot(t, tc.panel); !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
