package halogen_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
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

	err := hooks(shelves(bookshelf)).Boot()
	if err == nil || !strings.Contains(err.Error(), "it picks records by their title: name the column with the manager's RecordTitleAttribute") {
		t.Errorf("an Associate without a title boots with %v", err)
	}
}

func TestAResourceRefusesAManagerAddedTwice(t *testing.T) {
	bookshelf := func() halogen.RelationManagerItem {
		return halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books })
	}

	err := hooks(shelves(bookshelf(), halogen.NewRelationGroup("Shelved", bookshelf()))).Boot()
	if err == nil || !strings.Contains(err.Error(), "the relation manager of books is added twice: add it once") {
		t.Errorf("a manager added twice boots with %v", err)
	}
}

// photo is the input of a modal that uploads a file, which only a resource's
// own record and header actions take.
type photo struct {
	Path string `json:"path"`
}

type photograph struct{}

func (photograph) Definition(d *action.Definition[book, photo]) *action.Definition[book, photo] {
	return d.Schema(func(in *photo) []form.Component { return []form.Component{form.NewFileUpload(&in.Path)} })
}

func (photograph) Authorize(context.Context, *user, *book) error { return nil }

func (photograph) Handle(context.Context, *book, *user, photo) (*action.Result, error) {
	return nil, nil
}

type relabel struct{}

func (relabel) Definition(d *action.Definition[shelf, photo]) *action.Definition[shelf, photo] {
	return d.Schema(func(in *photo) []form.Component { return []form.Component{form.NewFileUpload(&in.Path)} })
}

func (relabel) Authorize(context.Context, *user, *shelf) error { return nil }

func (relabel) Handle(context.Context, *shelf, *user, photo) error { return nil }

func TestAResourceRefusesUploadsInABulkActionsModal(t *testing.T) {
	err := hooks(shelves().ToolbarActions(action.NewBulkAction(relabel{}))).Boot()
	if want := "its toolbar actions hold the relabel action, whose modal uploads files: a bulk action takes no uploads, only a record or header action does"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a bulk action that uploads boots with %v", err)
	}
}

func TestAPanelRefusesUploadsInAManagersModal(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).
		RecordActions(action.NewRecordAction(photograph{}))

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its photograph action's modal uploads files, which a relation manager's actions take none of: run it from the related resource's own pages"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

// receipt is a record action that downloads a book's receipt, which only
// the resource's own rows run.
type receipt struct{}

func (receipt) Definition(d *action.Definition[book, struct{}]) *action.Definition[book, struct{}] {
	return d.Downloads()
}

func (receipt) Authorize(context.Context, *user, *book) error { return nil }

func (receipt) Handle(context.Context, *book, *user, struct{}) (*action.Result, error) {
	return nil, nil
}

func TestAPanelRefusesADownloadInAManagersRows(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).
		RecordActions(action.NewRecordAction(receipt{}))

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its receipt action downloads a file, which a relation manager's rows can't: run it from the related resource's own pages"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAReorderableManager(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table {
			return table.New(table.NewTextColumn(&b.Title)).WithoutPagination().DefaultSortBy(table.NewSort(&b.ID, table.SortDirectionAsc)).Reorderable(&b.ID)
		})

	policy := open[book]()
	policy.Reorder = func() auth.Ability[user] { return everyone() }

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(bookshelf), books().Policy(policy)))
	if want := "the admin panel's shelves resource's books relation manager: its table is Reorderable, which orders every record of the related resource's scope: reorder the related records in their own resource"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAManagersExportOrImportThatItHasNot(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		HeaderActions(action.NewExportAction(), action.NewImportAction())

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(bookshelf), books()))
	for _, want := range []string{
		"its header holds the export action, but the manager has no export: give it one with Export",
		"its header holds the import action, but the manager has no import: give it one with Import",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

// retitle is a form action of a book's form, which only a resource's own
// create and edit forms run.
type retitle struct{}

func (retitle) Definition(d *action.Definition[book, struct{}]) *action.Definition[book, struct{}] {
	return d
}

func (retitle) Authorize(context.Context, *user, *book) error { return nil }

func (retitle) Handle(context.Context, *form.State, *book, *user) (*action.Result, error) {
	return action.None(), nil
}

// guess is a form action of the photograph modal's input.
type guess struct{}

func (guess) Definition(d *action.Definition[photo, struct{}]) *action.Definition[photo, struct{}] {
	return d
}

func (guess) Authorize(context.Context, *user, *photo) error { return nil }

func (guess) Handle(context.Context, *form.State, *photo, *user) (*action.Result, error) {
	return action.None(), nil
}

// caption is a record action whose modal shows a form action, which no
// route runs.
type caption struct{}

func (caption) Definition(d *action.Definition[book, photo]) *action.Definition[book, photo] {
	return d.Schema(func(in *photo) []form.Component {
		return []form.Component{form.NewTextInput(&in.Path).SuffixAction(action.NewFormAction(guess{}))}
	})
}

func (caption) Authorize(context.Context, *user, *book) error { return nil }

func (caption) Handle(context.Context, *book, *user, photo) (*action.Result, error) {
	return nil, nil
}

func TestAResourceRefusesAFormActionInAnActionsModal(t *testing.T) {
	err := hooks(books().RecordActions(action.NewRecordAction(caption{}))).Boot()
	if want := "the caption action's modal can't run the form actions guess: only a resource's create and edit forms and the form of a schema page that submits run them"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a modal with a form action boots with %v", err)
	}
}

func TestAPanelRefusesAFormActionInAManagersForm(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		Form(func(b *book) *form.Form {
			return form.New(form.NewTextInput(&b.Title).Required().SuffixAction(action.NewFormAction(retitle{})))
		}).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) })

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its form can't run the form actions retitle: only a resource's create and edit forms and the form of a schema page that submits run them"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAManagerThatLoadsItsTableAfterItsTab(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)).LazyLoaded() })

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its table can't load its records after its tab: a relation manager's tab loads them as it opens. Remove LazyLoaded()"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}
