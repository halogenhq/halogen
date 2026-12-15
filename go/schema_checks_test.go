package halogen_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func colored(color schema.Color, icon schema.Icon) *halogen.Resource[book, user] {
	return halogen.NewResource[book, user]().
		Policy(open[book]()).
		Table(func(b *book) *table.Table {
			return table.New(table.NewTextColumn(&b.Title).Color(color).Icon(icon))
		})
}

func TestAPanelRefusesAColorItDoesntRegisterAndAnIconItCantDraw(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Colors(halogen.NewColors().Register("teal", "#0d9488")).
		Resources(colored(schema.CustomColor("plum"), "not-a-lucide-icon")))
	for _, want := range []string{
		`the admin panel's books resource names the color plum, which the panel doesn't register: add it to the panel's colors, as NewColors().Register("plum", "#0d9488")`,
		`the admin panel's books resource names the icon "not-a-lucide-icon", which isn't one of Lucide 1.85.0's`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}

	message = boot(t, halogen.NewPanel("admin", everyone()).Resources(colored("custom:Plum", "custom:Shop Mark")))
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
	books := halogen.NewResource[book, user]().
		Policy(open[book]()).
		Form(func(b *book) *form.Form {
			return form.New(form.NewTextInput(&b.Title).HintIcon("not-a-lucide-icon"))
		}).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) })

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(books))
	if want := `the admin panel's books resource names the icon "not-a-lucide-icon", which isn't one of Lucide 1.85.0's`; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelDrawsItsRegisteredColorsLucidesIconsAndCustomOnes(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Colors(halogen.NewColors().Register("teal", "#0d9488")).
		Icons(map[schema.IconAlias]schema.Icon{schema.IconAliasDashboardNavigationItem: schema.CustomIcon("shop-mark")}).
		Resources(colored(schema.CustomColor("teal"), schema.IconBookOpen)))
	for _, refused := range []string{"names the color", "names the icon", "names the custom icon"} {
		if strings.Contains(message, refused) {
			t.Errorf("the boot error %s:\n%s", refused, message)
		}
	}
}

// plaque is a pin that shows on a shelf, whose picker offers the shelves.
type plaque struct {
	ID      int64  `json:"id"`
	ShelfID int64  `json:"shelf_id"`
	Shelf   *shelf `json:"shelf,omitzero" model:"belongs_to"`
	Label   string `json:"label"`
}

// blank is an action whose label and modal field are blank.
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
	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(books().RecordActions(action.NewRecordAction(blank{}))))
	if want := `the admin panel's books resource has an empty label on the action blank's modal's path (TextInput), the action blank: give each a label, as in Label("Publish")`; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesASelectOfRecordsThatItHasNoResourceOf(t *testing.T) {
	plaques := halogen.NewResource[plaque, user]().
		Policy(open[plaque]()).
		Form(func(p *plaque) *form.Form {
			return form.New(form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, "name"))
		}).
		Table(func(p *plaque) *table.Table { return table.New(table.NewTextColumn(&p.Label)) })

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(plaques))
	if want := "the admin panel's plaques resource: its shelf_id field relates to halogen_test.shelf, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if message := boot(t, halogen.NewPanel("admin", everyone()).Resources(plaques, shelves())); strings.Contains(message, "relates to") {
		t.Errorf("a select of records that the panel has a resource of fails:\n%s", message)
	}
}
