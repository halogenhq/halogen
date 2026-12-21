package halogen_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The models of these tests are fixtures of misuse: managers whose links
// don't fit their relation, whose records have no resource, or whose
// pickers have no title to show.

type shelf struct {
	ID     int64  `json:"id"`
	Name   string `json:"name"`
	Books  []book `json:"books,omitzero" model:"has_many"`
	Lent   []book `json:"lent,omitzero" model:"belongs_to_many"`
	Pins   []pin  `json:"pins,omitzero" model:"has_many"`
	Plaque *pin   `json:"plaque,omitzero" model:"has_one"`
}

// A loan is the join row that lends a book from a shelf.
type loan struct {
	Due   string `json:"due"`
	Title string `json:"title"`
	Slip  string `json:"slip"`
}

type renewal struct {
	Times int32 `json:"times"`
}

type book struct {
	ID      int64  `json:"id"`
	ShelfID *int64 `json:"shelf_id"`
	Title   string `json:"title"`
}

// A pin can't leave its shelf.
type pin struct {
	ID      int64 `json:"id"`
	ShelfID int64 `json:"shelf_id"`
	Label   string
}

func shelves(managers ...halogen.RelationManagerItem) *halogen.Resource[shelf, user] {
	return panels.NewResource[shelf]().
		Policy(open[shelf]()).
		Table(func(s *shelf) *table.Table { return table.New(table.NewTextColumn(&s.Name)) }).
		RelationManagers(managers...)
}

func books() *halogen.Resource[book, user] {
	return panels.NewResource[book]().
		Policy(open[book]()).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) })
}

func TestAPanelRefusesAManagerWhoseLinksDontFitItsRelation(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDetachAction())
	pins := panels.NewRelationManager(func(s *shelf) *[]pin { return &s.Pins }).
		RecordActions(action.NewDissociateAction())

	plaque := panels.NewHasOneRelationManager(func(s *shelf) **pin { return &s.Plaque }).
		RecordActions(action.NewDetachAction())

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf, pins, plaque), books()))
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
	pins := panels.NewRelationManager(func(s *shelf) *[]pin { return &s.Pins })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(pins), books()))
	if want := "the admin panel's shelves resource's pins relation manager: the panel has no resource of pin"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAResourceRefusesAManagerOverAResourceThatNestsUnderAnother(t *testing.T) {
	loose := books()

	err := hooks(shelves(halogen.NewResourceRelationManager(loose))).Boot()
	if want := "its relation manager over the books resource lists records that don't nest under it: nest that resource with ParentResource(shelves, ..)"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a manager over a resource of its own boots with %v", err)
	}
}

func TestAManagerHiddenOnTheCreatePageHidesNothing(t *testing.T) {
	pins := panels.NewRelationManager(func(s *shelf) *[]pin { return &s.Pins }).HiddenOn(schema.OperationCreate)

	err := hooks(shelves(pins)).Boot()
	if want := `HiddenOn("create") hides nothing, since a relation manager shows on a record's edit and View pages alone`; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a manager hidden on the create page boots with %v", err)
	}
}

func TestAResourceRefusesAPickerWithoutATitle(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		HeaderActions(action.NewAssociateAction())

	err := hooks(shelves(bookshelf)).Boot()
	if err == nil || !strings.Contains(err.Error(), "it picks records by their title: name the column with the manager's RecordTitleAttribute") {
		t.Errorf("an Associate without a title boots with %v", err)
	}
}

func TestAResourceRefusesAManagerAddedTwice(t *testing.T) {
	bookshelf := func() halogen.RelationManagerItem {
		return panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books })
	}

	err := hooks(shelves(bookshelf(), halogen.NewRelationGroup("Shelved", bookshelf()))).Boot()
	if err == nil || !strings.Contains(err.Error(), "the relation manager of books is added twice: add it once") {
		t.Errorf("a manager added twice boots with %v", err)
	}
}

// Only a resource's own record and header actions take an upload.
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
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).
		RecordActions(action.NewRecordAction(photograph{}))

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its photograph action's modal uploads files, which a relation manager's actions take none of: run it from the related resource's own pages"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

// Only the resource's own rows run a download.
type receipt struct{}

func (receipt) Definition(d *action.Definition[book, struct{}]) *action.Definition[book, struct{}] {
	return d.Downloads()
}

func (receipt) Authorize(context.Context, *user, *book) error { return nil }

func (receipt) Handle(context.Context, *book, *user, struct{}) (*action.Result, error) {
	return nil, nil
}

func TestAPanelRefusesADownloadInAManagersRows(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).
		RecordActions(action.NewRecordAction(receipt{}))

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its receipt action downloads a file, which a relation manager's rows can't: run it from the related resource's own pages"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAReorderableManager(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table {
			return table.New(table.NewTextColumn(&b.Title)).WithoutPagination().DefaultSortBy(table.NewSort(&b.ID, table.SortDirectionAsc)).Reorderable(&b.ID)
		})

	policy := open[book]()
	policy.Reorder = func() auth.Ability[user] { return everyone() }

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf), books().Policy(policy)))
	if want := "the admin panel's shelves resource's books relation manager: its table is Reorderable, which orders every record of the related resource's scope: reorder the related records in their own resource"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAManagersExportOrImportThatItHasNot(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		HeaderActions(action.NewExportAction(), action.NewImportAction())

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf), books()))
	for _, want := range []string{
		"its header holds the export action, but the manager has no export: give it one with Export",
		"its header holds the import action, but the manager has no import: give it one with Import",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

// Only a resource's own create and edit forms run it.
type retitle struct{}

func (retitle) Definition(d *action.Definition[book, struct{}]) *action.Definition[book, struct{}] {
	return d
}

func (retitle) Authorize(context.Context, *user, *book) error { return nil }

func (retitle) Handle(context.Context, *form.State, *book, *user) (*action.Result, error) {
	return action.None(), nil
}

type guess struct{}

func (guess) Definition(d *action.Definition[photo, struct{}]) *action.Definition[photo, struct{}] {
	return d
}

func (guess) Authorize(context.Context, *user, *photo) error { return nil }

func (guess) Handle(context.Context, *form.State, *photo, *user) (*action.Result, error) {
	return action.None(), nil
}

// No route runs the form action in its modal.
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
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		Form(func(b *book) *form.Form {
			return form.New(form.NewTextInput(&b.Title).Required().SuffixAction(action.NewFormAction(retitle{})))
		}).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its form can't run the form actions retitle: only a resource's create and edit forms and the form of a schema page that submits run them"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAManagerThatLoadsItsTableAfterItsTab(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)).LazyLoaded() })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf), books()))
	if want := "the admin panel's shelves resource's books relation manager: its table can't load its records after its tab: a relation manager's tab loads them as it opens. Remove LazyLoaded()"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesAJoinRowFormThatTheAttachModalCantShow(t *testing.T) {
	lent := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Lent }).
		JoinRowForm(func(l *loan) *form.Form {
			return form.New(form.NewTextInput(&l.Due).Unique(), form.NewFileUpload(&l.Slip))
		})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(lent), books()))
	for _, want := range []string{
		"its JoinRowForm shows in the attach modal, which its header doesn't hold: add action.NewAttachAction to HeaderActions",
		"its JoinRowForm checks due with Unique, which a join row can't take: give the join table a unique index",
		"its JoinRowForm has slip, a file field, which the attach modal doesn't upload",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesAJoinRowFormWithoutAJoinTable(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		JoinRowForm(func(l *loan) *form.Form { return form.New(form.NewTextInput(&l.Due)) })

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(bookshelf), books()))
	if want := "its JoinRowForm writes a join row, which the books relation, a has_many, has none of: remove it"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesJoinRowColumnsThatDontReadTheManagersJoinRow(t *testing.T) {
	lent := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Lent }).
		Table(func(*book) *table.Table {
			return table.New(
				table.NewJoinRowTextColumn(func(l *loan) *string { return &l.Due }),
				table.NewJoinRowTextColumn(func(l *loan) *string { return &l.Title }),
				table.NewJoinRowTextColumn(func(r *renewal) *int32 { return &r.Times }),
			)
		})
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		Table(func(*book) *table.Table {
			return table.New(table.NewJoinRowTextColumn(func(l *loan) *string { return &l.Due }))
		})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(lent, bookshelf), books()))
	for _, want := range []string{
		"its table's title column reads the join row, but book has a column of that name too, which the row shows in its place: rename the join row's column",
		"its table's times column reads the join row renewal, but the manager's join row is loan",
		"its table shows the due column of a join row, which the books relation, a has_many, has none of: show a column of book",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesAJoinRowColumnOutsideAManager(t *testing.T) {
	catalog := books().Table(func(b *book) *table.Table {
		return table.New(table.NewTextColumn(&b.Title), table.NewJoinRowTextColumn(func(l *loan) *string { return &l.Due }))
	})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(), catalog))
	if want := "its table shows the due column of the join row loan, which only a relation manager's table reads, for the join row that links each record to its owner: show it there"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAPanelRefusesASortableJoinRowColumn(t *testing.T) {
	lent := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Lent }).
		Table(func(*book) *table.Table {
			return table.New(table.NewJoinRowTextColumn(func(l *loan) *string { return &l.Due }).Sortable())
		})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(lent), books()))
	if want := "the due column shows a column of the join row loan, which the list neither sorts nor searches by: leave Sortable and Searchable off"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestAResourceRefusesAManagersModelLabelOnItsOwnTable(t *testing.T) {
	err := hooks(books().Table(func(b *book) *table.Table {
		return table.New(table.NewTextColumn(&b.Title)).ModelLabel("volume")
	})).Boot()
	if want := "its table's ModelLabel and PluralModelLabel name a relation manager's records: name the resource's with its own ModelLabel and PluralModelLabel"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a resource's table with a model label boots with %v", err)
	}
}

func TestAPanelRefusesAManagersTranslatedModelLabelWithoutItsPlural(t *testing.T) {
	words := i18n.NewCatalog("library", "loan").Messages("en", []byte(`{"loan": "loan"}`))
	lent := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Lent }).
		Table(func(b *book) *table.Table {
			return table.New(table.NewTextColumn(&b.Title)).ModelLabel(words.Label("loan"))
		})

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(shelves(lent), books()))
	if want := "the table's ModelLabel from a catalog derives no plural: give PluralModelLabel too"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

// A room reaches its aisles' tomes through them, holds stickers and signs
// by their type and key, and shares labels with other records through a
// polymorphic join table.
type room struct {
	ID       int64     `json:"id"`
	Name     string    `json:"name"`
	Aisles   []aisle   `json:"aisles,omitzero" model:"has_many"`
	Tomes    []tome    `json:"tomes,omitzero" model:"has_many_through,through=aisles.tomes"`
	Stickers []sticker `json:"stickers,omitzero" model:"morph_many,name=stuck"`
	Signs    []sign    `json:"signs,omitzero" model:"morph_many,name=hung"`
	Labels   []label   `json:"labels,omitzero" model:"morph_to_many,name=labelable"`
}

type aisle struct {
	ID     int64  `json:"id"`
	RoomID int64  `json:"room_id"`
	Tomes  []tome `json:"tomes,omitzero" model:"has_many"`
}

type tome struct {
	ID      int64  `json:"id"`
	AisleID int64  `json:"aisle_id"`
	Title   string `json:"title"`
}

// A sticker can't come off what it's stuck to.
type sticker struct {
	ID        int64  `json:"id"`
	StuckType string `json:"stuck_type"`
	StuckID   int64  `json:"stuck_id"`
	Motto     string `json:"motto"`
}

// A sign comes down from where it hangs.
type sign struct {
	ID       int64   `json:"id"`
	HungType *string `json:"hung_type"`
	HungID   *int64  `json:"hung_id"`
	Text     string  `json:"text"`
}

type label struct {
	ID    int64  `json:"id"`
	Name  string `json:"name"`
	Rooms []room `json:"rooms,omitzero" model:"morphed_by_many,name=labelable"`
}

// A labelling is the join row that puts a label on a room.
type labelling struct {
	Color string `json:"color"`
}

func listed[M any](column func(m *M) *string) *halogen.Resource[M, user] {
	return panels.NewResource[M]().
		Policy(open[M]()).
		Table(func(m *M) *table.Table { return table.New(table.NewTextColumn(column(m))) })
}

func rooms(managers ...halogen.RelationManagerItem) halogen.PanelResource[user] {
	return listed(func(r *room) *string { return &r.Name }).RelationManagers(managers...)
}

func roomsKinds(roomManagers []halogen.RelationManagerItem, labelManagers ...halogen.RelationManagerItem) []halogen.PanelResource[user] {
	return []halogen.PanelResource[user]{
		rooms(roomManagers...),
		listed(func(t *tome) *string { return &t.Title }),
		listed(func(s *sticker) *string { return &s.Motto }),
		listed(func(s *sign) *string { return &s.Text }),
		listed(func(l *label) *string { return &l.Name }).RelationManagers(labelManagers...),
	}
}

func TestAPanelTakesAManagerOverEachKindOfRelation(t *testing.T) {
	tomes := panels.NewRelationManager(func(r *room) *[]tome { return &r.Tomes }).
		Table(func(t *tome) *table.Table { return table.New(table.NewTextColumn(&t.Title)) })
	signs := panels.NewRelationManager(func(r *room) *[]sign { return &r.Signs }).
		RecordTitleAttribute(func(s *sign) *string { return &s.Text }).
		Form(func(s *sign) *form.Form { return form.New(form.NewTextInput(&s.Text).Required()) }).
		Table(func(s *sign) *table.Table { return table.New(table.NewTextColumn(&s.Text)) }).
		HeaderActions(action.NewCreateAction(), action.NewAssociateAction()).
		RecordActions(action.NewEditAction(), action.NewDissociateAction()).
		ToolbarActions(action.NewDissociateBulkAction())
	labels := panels.NewRelationManager(func(r *room) *[]label { return &r.Labels }).
		RecordTitleAttribute(func(l *label) *string { return &l.Name }).
		Table(func(l *label) *table.Table {
			return table.New(table.NewTextColumn(&l.Name), table.NewJoinRowTextColumn(func(l *labelling) *string { return &l.Color }))
		}).
		JoinRowForm(func(l *labelling) *form.Form { return form.New(form.NewTextInput(&l.Color).Required()) }).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDetachAction())
	labelled := panels.NewRelationManager(func(l *label) *[]room { return &l.Rooms }).
		RecordTitleAttribute(func(r *room) *string { return &r.Name }).
		Table(func(r *room) *table.Table { return table.New(table.NewTextColumn(&r.Name)) }).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDetachAction())

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(roomsKinds([]halogen.RelationManagerItem{tomes, signs, labels}, labelled)...))
	for _, resource := range []string{"rooms resource", "labels resource"} {
		if strings.Contains(message, resource) {
			t.Errorf("the %s fails:\n%s", resource, message)
		}
	}
}

func TestAPanelRefusesAManagerThatWritesThroughAHasManyThrough(t *testing.T) {
	tomes := panels.NewRelationManager(func(r *room) *[]tome { return &r.Tomes }).
		RecordTitleAttribute(func(t *tome) *string { return &t.Title }).
		HeaderActions(action.NewCreateAction(), action.NewAssociateAction()).
		RecordActions(action.NewDissociateAction())

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(roomsKinds([]halogen.RelationManagerItem{tomes})...))
	for _, want := range []string{
		"its create action creates through the tomes relation, a has_many_through, which only reads: give the action its own create with CreateFunc, or the manager a CreateRecordFunc, or leave the action out of HeaderActions",
		"its associate action links records to the owner, but the tomes relation, a has_many_through, only reads: remove it",
		"its dissociate action links records to the owner, but the tomes relation, a has_many_through, only reads: remove it",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesAPolymorphicManagerWhoseLinksDontFitItsRelation(t *testing.T) {
	stickers := panels.NewRelationManager(func(r *room) *[]sticker { return &r.Stickers }).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDissociateAction())
	labels := panels.NewRelationManager(func(r *room) *[]label { return &r.Labels }).
		RecordTitleAttribute(func(l *label) *string { return &l.Name }).
		HeaderActions(action.NewAssociateAction())

	message := boot(t, halogen.NewPanel("admin", everyone).Resources(roomsKinds([]halogen.RelationManagerItem{stickers, labels})...))
	for _, want := range []string{
		"its attach action links through a join table, which the stickers relation, a morph_many, has none of: use action.NewAssociateAction",
		"it can't dissociate a record: its columns stuck_type and stuck_id hold no NULL. Make both of sticker's fields pointers",
		"its associate action sets a foreign key, which the labels relation, a morph_to_many, has none of: use action.NewAttachAction",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
