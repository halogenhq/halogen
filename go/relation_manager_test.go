package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/table"
)

// The models of these tests are fixtures of misuse: managers whose links
// don't fit their relation, whose records have no resource, or whose
// pickers have no title to show.

type shelf struct {
	ID     int64  `json:"id"`
	Name   string `json:"name"`
	Books  []book `json:"books,omitzero" model:"has_many"`
	Pins   []pin  `json:"pins,omitzero" model:"has_many"`
	Plaque *pin   `json:"plaque,omitzero" model:"has_one"`
}

type book struct {
	ID      int64  `json:"id"`
	ShelfID *int64 `json:"shelf_id"`
	Title   string `json:"title"`
}

// pin's shelf is never empty, so a pin can't leave its shelf.
type pin struct {
	ID      int64 `json:"id"`
	ShelfID int64 `json:"shelf_id"`
	Label   string
}

func shelves(managers ...halogen.RelationManagerItem) *halogen.Resource[shelf, user] {
	return halogen.NewResource[shelf, user]().
		Policy(open[shelf]()).
		Table(func(s *shelf) *table.Table { return table.New(table.NewTextColumn(&s.Name)) }).
		RelationManagers(managers...)
}

func books() *halogen.Resource[book, user] {
	return halogen.NewResource[book, user]().
		Policy(open[book]()).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) })
}

func TestAPanelRefusesAManagerWhoseLinksDontFitItsRelation(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDetachAction())
	pins := halogen.NewRelationManager[user](func(s *shelf) *[]pin { return &s.Pins }).
		RecordActions(action.NewDissociateAction())

	plaque := halogen.NewHasOneRelationManager[user](func(s *shelf) **pin { return &s.Plaque }).
		RecordActions(action.NewDetachAction())

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(bookshelf, pins, plaque), books()))
	for _, want := range []string{
		"its attach action links through a join table, which the books relation, a has_many, has none of: use action.NewAssociateAction",
		"its detach action links through a join table, which the books relation, a has_many, has none of: use action.NewDissociateAction",
		"it can't dissociate a record: its foreign key shelf_id holds no NULL",
		"its detach action links through a join table, which the plaque relation, a has_one, has none of: use action.NewDissociateAction",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesAManagerWithoutTheResourceOfItsRecords(t *testing.T) {
	pins := halogen.NewRelationManager[user](func(s *shelf) *[]pin { return &s.Pins })

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(pins), books()))
	if want := "the admin panel's shelves resource's pins relation manager: the panel has no resource of pin"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAResourceRefusesAPickerWithoutATitle(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		HeaderActions(action.NewAssociateAction())

	err := shelves(bookshelf).Boot()
	if err == nil || !strings.Contains(err.Error(), "it picks records by their title: name the column with the manager's RecordTitleAttribute") {
		t.Errorf("an Associate without a title boots with %v", err)
	}
}

func TestAResourceRefusesAManagerAddedTwice(t *testing.T) {
	bookshelf := func() halogen.RelationManagerItem {
		return halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books })
	}

	err := shelves(bookshelf(), halogen.NewRelationGroup("Shelved", bookshelf())).Boot()
	if err == nil || !strings.Contains(err.Error(), "the relation manager of books is added twice: add it once") {
		t.Errorf("a manager added twice boots with %v", err)
	}
}
