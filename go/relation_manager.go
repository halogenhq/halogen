package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/str"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// RelationManager is the table of the records of one relation of an owner
// model O, under the owner's edit and View pages: its related records of
// type R, with the manager's own form and table, which create and edit them
// in modals. The panel's resource of R bounds what it reads and writes:
// its policy authorizes each read and write, and its scope, tenant and
// QueryFunc included, narrows the records, so a manager reaches no record
// that the related resource doesn't. The owner's edit page needs its own
// policy's Update, and its View page its View, whose managers leave out
// the built-in actions that write unless WithoutReadOnly keeps them.
//
// Go infers O and R from the relation's field, so a manager names its users
// alone:
//
//	panels.NewRelationManager(func(u *models.User) *[]models.Post { return &u.Posts })
type RelationManager[O, R any, U auth.Authenticatable] struct {
	engine *relationManager
}

// An owner and a related record cross it as an any that holds the *O and the *R.
type relationManager struct {
	site      callsite.Site
	owner, of rows.Model
	// relation returns owner's field of the relation, and related the query of its related records.
	relation func(owner any) any
	related  func(owner any, name string) rows.Rows
	declared *resource
	title    string
	titleKey *i18n.Label
	icon     schema.Icon
	eager    bool
	badge    func(ctx context.Context, owner any) (*schema.NavigationBadge, error)
	visible  func(ctx context.Context, owner any) bool
	header   []action.Item
	// Set once HeaderActions replaced the header's default.
	headerDeclared bool
	// The join row's struct that JoinRowForm lays out, and the form, which the attach modal shows below its picker.
	joinRow  reflect.Type
	joinForm func() (bind.Form, error)
	// The nested resource that NewResourceRelationManager lists, nil for a manager of a relation.
	nested *resource
	// The record's page that HiddenOn leaves it off, once hides is set.
	hidden ownerPage
	hides  bool
	// Whether the owner's View page has the manager's built-in writes too.
	withoutReadOnly bool
	problems        []error

	// What the panel resolves, once for each resource of R it binds to.
	booted   bool
	bootErr  error
	resolved bind.Relation
	localKey []int
	foreign  []int
	nullable bool
	// A morph_many relation's type column, which holds the owner's morph name beside its key in foreign, and its
	// field of R.
	morphType      bind.TypeColumn
	morphTypeField []int
	headerSet      []bind.ActionItem
	// The actions that link records to the owner and unlink them, among attach, associate, detach and dissociate.
	links   []string
	pickers map[string]bind.Records
	bound   map[*resource]*resource
	// The owner's key, which a join row's parent column holds.
	ownerKey   []int
	joinFields bind.Form
}

// NewRelationManager returns the manager of relation, the owner's field of
// a has_many, has_many_through, morph_many, belongs_to_many, morph_to_many or
// morphed_by_many relationship, labelled with the relationship's name as a
// headline, such as "Reviewed Posts". Its header creates a record, and its
// rows edit and delete one, unless it sets its own actions. A
// has_many_through relationship only reads, so its header creates nothing
// by default.
func (Typed[U]) NewRelationManager[O, R any](relation func(owner *O) *[]R) *RelationManager[O, R, U] {
	return newRelationManager[U, O, R](func(owner *O) any { return relation(owner) })
}

// NewHasOneRelationManager returns the manager of relation, the owner's
// field of a has_one relationship, as NewRelationManager does of a has_many
// one: its table holds the owner's one related record, which its foreign
// key relates.
func (Typed[U]) NewHasOneRelationManager[O, R any](relation func(owner *O) **R) *RelationManager[O, R, U] {
	return newRelationManager[U, O, R](func(owner *O) any { return relation(owner) })
}

func newRelationManager[U auth.Authenticatable, O, R any](relation func(owner *O) any) *RelationManager[O, R, U] {
	return &RelationManager[O, R, U]{&relationManager{
		site:  callsite.Here(),
		owner: rows.ModelOf[O](), of: rows.ModelOf[R](),
		relation: valueOver(relation),
		related: func(owner any, name string) rows.Rows {
			return rows.Of(model.Related[R](rows.As[O](owner), name))
		},
		declared: For[U]().NewResource[R]().ToolbarActions().engine,
		header:   []action.Item{createAction{}},
		bound:    map[*resource]*resource{},
	}}
}

type createAction struct{}

func (createAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: bind.NewBuiltinAction(bind.BuiltinCreate, bind.ActionPage)}, nil
}

// Title sets the text of the manager's tab and heading.
func (m *RelationManager[O, R, U]) Title[T i18n.Words](title T) *RelationManager[O, R, U] {
	m.engine.title, m.engine.titleKey = messages.WordsOf(title)

	return m
}

// Icon sets the icon before the text of the manager's tab.
func (m *RelationManager[O, R, U]) Icon(icon schema.Icon) *RelationManager[O, R, U] {
	m.engine.icon = icon

	return m
}

// Eager sends the manager's table with the page, rather than when its tab
// shows it.
func (m *RelationManager[O, R, U]) Eager() *RelationManager[O, R, U] {
	m.engine.eager = true

	return m
}

// WithoutReadOnly gives the owner's View page every action of the manager, as
// its Edit page has them. Without it, that page leaves out the built-in
// actions that write, such as Create, Edit, Delete and Attach, and Import. The
// application's own actions, View and Export show there either way, and each
// asks for its own ability.
func (m *RelationManager[O, R, U]) WithoutReadOnly() *RelationManager[O, R, U] {
	m.engine.withoutReadOnly = true

	return m
}

// HiddenOn leaves the manager off the record's page of operation,
// schema.OperationEdit or schema.OperationView, as for records that the
// edit form writes already: its endpoints answer that page with a 404.
func (m *RelationManager[O, R, U]) HiddenOn(operation schema.Operation) *RelationManager[O, R, U] {
	m.engine.hide(operation)

	return m
}

// BadgeFunc shows the badge that badge gives for the owner on the manager's
// tab, such as how many related records await something, or none for nil.
// The page loads the badges after it shows, so a badge that counts holds up
// no visit; badge reads the owner's records itself, outside the related
// resource's scope, so it narrows its own query as the scope would.
func (m *RelationManager[O, R, U]) BadgeFunc(badge func(ctx context.Context, owner *O) (*schema.NavigationBadge, error)) *RelationManager[O, R, U] {
	m.engine.badge = readOver(badge)

	return m
}

// VisibleFunc shows the manager only on the owners, and to the users, that
// visible accepts: a hidden manager's tab is absent, and its endpoints
// answer 404.
func (m *RelationManager[O, R, U]) VisibleFunc(visible func(owner *O, user *U) bool) *RelationManager[O, R, U] {
	m.engine.visible = func(ctx context.Context, owner any) bool {
		return visible(rows.As[O](owner), auth.User[U](ctx))
	}

	return m
}

// RecordTitleAttribute names the column that titles a related record, which
// Attach and Associate search and show their choices by.
func (m *RelationManager[O, R, U]) RecordTitleAttribute[V any](field func(p *R) *V) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).RecordTitleAttribute(field)

	return m
}

// Form sets the form of the manager's create and edit modals, over a probe
// of R.
func (m *RelationManager[O, R, U]) Form[F FormSchema](build func(p *R) F) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).Form(build)

	return m
}

// FormWithExtra sets the manager's form with fields that no column of R
// stores, as a resource's FormWithExtra does, which the manager's hooks read
// with form.Extra.
func (m *RelationManager[O, R, U]) FormWithExtra[I any, F FormSchema](build func(p *R, in *I) F) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).FormWithExtra(build)

	return m
}

// JoinRowForm sets the fields that the attach modal shows below its select
// of records, over a probe of J, the struct of the join table's columns that
// the table's join-row columns read. An attach validates them and writes
// what they hold into the join row of each record that it links; a column
// that no field writes keeps its default. It needs a belongs_to_many,
// morph_to_many or morphed_by_many relation and action.NewAttachAction in
// the header. The modal uploads no
// file and runs no AfterStateUpdated, and a select gives its choices with
// Options.
func (m *RelationManager[O, R, U]) JoinRowForm[J any, F FormSchema](build func(row *J) F) *RelationManager[O, R, U] {
	m.engine.joinRow = reflect.TypeFor[J]()
	m.engine.joinForm = func() (bind.Form, error) {
		probe, row := bind.NewProbe[J]()
		return bind.Declared(func() (bind.Form, error) { return build(row).BindForm(probe) })
	}

	return m
}

// Table sets the manager's table, over a probe of R.
func (m *RelationManager[O, R, U]) Table[T TableSchema](build func(p *R) T) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).Table(build)

	return m
}

// RulesFunc adds the rules that rules returns, for the user and the record,
// to the field of the manager's form that writes field's column, as a
// resource's RulesFunc does.
func (m *RelationManager[O, R, U]) RulesFunc[V any](field func(p *R) *V, rules func(ctx context.Context, record *R) ([]validation.Rule, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).RulesFunc(field, rules)

	return m
}

// FormLockedFunc locks the manager's edit modal on the related records that
// locked gives a reason for, as a resource's FormLockedFunc locks its edit
// page.
func (m *RelationManager[O, R, U]) FormLockedFunc(locked func(ctx context.Context, record *R) (string, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).FormLockedFunc(locked)

	return m
}

// MutateBeforeFill changes the values that the manager's edit modal starts
// from, as a resource's MutateBeforeFill does.
func (m *RelationManager[O, R, U]) MutateBeforeFill(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).MutateBeforeFill(hook)

	return m
}

// MutateBeforeCreate changes the values that the manager's create modal
// writes, as a resource's MutateBeforeCreate does.
func (m *RelationManager[O, R, U]) MutateBeforeCreate(hook func(ctx context.Context, data *form.FormData[R]) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).MutateBeforeCreate(hook)

	return m
}

// MutateBeforeSave changes the values that the manager's edit modal writes,
// as a resource's MutateBeforeSave does.
func (m *RelationManager[O, R, U]) MutateBeforeSave(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).MutateBeforeSave(hook)

	return m
}

// CreatedNotificationFunc sets the toast of a record that the manager's
// create modal created, or none for nil, in place of the panel's
// "Created".
func (m *RelationManager[O, R, U]) CreatedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).CreatedNotificationFunc(notification)

	return m
}

// SavedNotificationFunc sets the toast of a record that the manager's edit
// modal saved, or none for nil, in place of the panel's "Saved".
func (m *RelationManager[O, R, U]) SavedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).SavedNotificationFunc(notification)

	return m
}

// BeforeCreate sets the hook that runs before the manager creates a related
// record, as a resource's BeforeCreate does. The related resource's own
// hooks don't run on the manager's writes, so an invariant that both keep
// is the hook of each.
func (m *RelationManager[O, R, U]) BeforeCreate(hook func(ctx context.Context) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).BeforeCreate(hook)

	return m
}

// AfterCreate sets the hook that runs once the manager created a related
// record, as a resource's AfterCreate does.
func (m *RelationManager[O, R, U]) AfterCreate(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).AfterCreate(hook)

	return m
}

// BeforeSave sets the hook that runs before the manager saves a related
// record, as a resource's BeforeSave does.
func (m *RelationManager[O, R, U]) BeforeSave(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).BeforeSave(hook)

	return m
}

// AfterSave sets the hook that runs once the manager saved a related
// record, as a resource's AfterSave does.
func (m *RelationManager[O, R, U]) AfterSave(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).AfterSave(hook)

	return m
}

// BeforeDelete sets the hook that runs before the manager deletes a related
// record, as a resource's BeforeDelete does.
func (m *RelationManager[O, R, U]) BeforeDelete(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).BeforeDelete(hook)

	return m
}

// AfterDelete sets the hook that runs once the manager deleted a related
// record, as a resource's AfterDelete does.
func (m *RelationManager[O, R, U]) AfterDelete(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).AfterDelete(hook)

	return m
}

// CreateRecordFunc creates the related record through write in place of the
// model's insert, as a resource's CreateRecordFunc does. write receives the
// record with a has_one or has_many relation's foreign key set, or a
// morph_many relation's type and key, and the manager attaches the one that
// it returns through a relation with a join table. A has_many_through
// relation relates nothing, so its Create needs one of these creates. The
// header's action.NewCreateAction with a CreateFunc of its own takes that
// one.
func (m *RelationManager[O, R, U]) CreateRecordFunc(write func(ctx context.Context, record *R) (*R, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).CreateRecordFunc(write)

	return m
}

// SaveRecordFunc saves the related record through write in place of the
// model's update, as a resource's SaveRecordFunc does. The related
// resource's own doesn't replace the manager's saves.
func (m *RelationManager[O, R, U]) SaveRecordFunc(write func(ctx context.Context, record *R, values db.Values) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).SaveRecordFunc(write)

	return m
}

// DeleteRecordFunc deletes the related record through write in place of the
// related resource's delete, its DeleteRecordFunc included.
func (m *RelationManager[O, R, U]) DeleteRecordFunc(write func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).DeleteRecordFunc(write)

	return m
}

// HeaderActions sets the actions of the manager's header, by default
// action.NewCreateAction(), or none for a has_many_through relation: any of
// it, action.NewAttachAction() for a belongs_to_many, morph_to_many or
// morphed_by_many relation and action.NewAssociateAction() for a has_many or
// morph_many one.
//
// It takes the owner's actions too: a record action or an
// action.NewURLAction over O runs on the owner at its own URL, under its own
// policy, and shows on a read-only manager.
//
//	HeaderActions(action.NewCreateAction(), action.NewRecordAction(SyncOrders{}))
func (m *RelationManager[O, R, U]) HeaderActions(items ...action.Item) *RelationManager[O, R, U] {
	m.engine.header, m.engine.headerDeclared = items, true

	return m
}

// Export sets the export of the owner's related records, which build
// returns over p, a probe of the related model, as a resource's Export does
// of its list: the default header shows it after Create, and it exports the
// records that the manager's table lists, under the related resource's
// policy. action.NewExportAction() places it in a header of the manager's
// own.
func (m *RelationManager[O, R, U]) Export[E ExportSchema](build func(p *R) E) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).Export(build)

	return m
}

// Import sets the import of records related to the owner, which build
// returns over p, a probe of the related model, as a resource's Import
// does: each row writes through the manager's form, related to the owner,
// under the related resource's policy. The default header shows it after
// Create, and action.NewImportAction() places it in a header of the
// manager's own.
func (m *RelationManager[O, R, U]) Import[I ImportSchema](build func(p *R) I) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).Import(build)

	return m
}

// ImportWithExtra sets the import as Import does, with the probe of the
// extra input that FormWithExtra gave the manager's form, as a resource's
// ImportWithExtra does.
func (m *RelationManager[O, R, U]) ImportWithExtra[E any, I ImportSchema](build func(p *R, in *E) I) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).ImportWithExtra(build)

	return m
}

// RecordActions sets the actions of each row, by default a menu of the
// built-in Edit and Delete, which open the manager's form in a modal and
// delete the record: any record action, and action.NewDetachAction() or
// action.NewDissociateAction(), which unlink the record from the owner. An
// action that changes the record needs the related policy's Update beside
// its own Authorize.
func (m *RelationManager[O, R, U]) RecordActions(items ...action.Item) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).RecordActions(items...)

	return m
}

// ToolbarActions sets the bulk actions of the manager's toolbar, by default
// none.
func (m *RelationManager[O, R, U]) ToolbarActions(items ...action.Item) *RelationManager[O, R, U] {
	(&Resource[R, U]{engine: m.engine.declared}).ToolbarActions(items...)

	return m
}

func (m *RelationManager[O, R, U]) registered() []registeredManager {
	return m.engine.registered()
}

func (m *relationManager) registered() []registeredManager {
	return []registeredManager{{manager: m}}
}

func (m *relationManager) name() string {
	if m.nested != nil {
		return m.nestedName()
	}

	return m.resolved.Name
}

func (m *relationManager) ownerModel() reflect.Type {
	if m.nested != nil {
		return m.nestedOwner()
	}

	return m.owner.Type()
}

func (m *relationManager) relatedModel() reflect.Type {
	return m.of.Type()
}

func (m *relationManager) user() reflect.Type {
	return m.declared.users.Type()
}

func (m *relationManager) tab(ctx context.Context) schema.RelationManagerTab {
	if m.nested != nil {
		return schema.RelationManagerTab{Name: m.name(), Label: m.nested.Labels().In(ctx).NavigationLabel, Icon: m.nested.navigation.icon}
	}
	label := m.title
	if m.titleKey != nil {
		label = m.titleKey.Message(ctx)
	}
	if label == "" {
		label = names.Headline(m.resolved.Name)
	}

	return schema.RelationManagerTab{Name: m.resolved.Name, Label: label, Icon: m.icon}
}

func (m *relationManager) isEager() bool {
	return m.eager
}

func (m *relationManager) hasBadge() bool {
	return m.badge != nil
}

func (m *relationManager) isVisibleFor(ctx context.Context, owner any) bool {
	return m.visible == nil || m.visible(ctx, owner)
}

func (m *relationManager) badgeFor(ctx context.Context, owner any) (*schema.NavigationBadge, error) {
	return m.badge(ctx, owner)
}

func (m *relationManager) headerActions() []bind.ActionItem {
	return m.headerSet
}

func (m *relationManager) ownerActions() []bind.ActionItem {
	return slices.DeleteFunc(slices.Clone(m.headerSet), func(item bind.ActionItem) bool { return !item.Action.OnOwner })
}

func (m *relationManager) resolve() error {
	if m.booted {
		return m.bootErr
	}
	m.booted = true
	if m.nested != nil {
		m.bootErr = errors.Join(append(m.problems, m.resolveNested()...)...)
		return m.bootErr
	}
	m.bootErr = errors.Join(append(m.problems, m.resolveOnce()...)...)

	return m.bootErr
}

func (m *relationManager) resolveOnce() []error {
	probe := bind.ProbeOfNew(m.owner.New())
	relation, err := probe.Relation(m.relation(probe.Value()))
	if err != nil {
		return []error{err}
	}
	m.resolved = relation
	if !slices.Contains([]string{"has_one", "has_many", "has_many_through", "morph_many", "belongs_to_many", "morph_to_many", "morphed_by_many"}, relation.Kind) {
		return []error{fmt.Errorf("its %s relation is a %s: a relation manager takes a has_one, a has_many, a has_many_through, a morph_many, a belongs_to_many, a morph_to_many or a morphed_by_many", relation.Name, relation.Kind)}
	}
	var problems []error
	switch {
	case m.joins():
		key, err := model.KeyField(m.owner.Type())
		if err != nil {
			return []error{err}
		}
		m.ownerKey = key.Index
	case !m.isThrough():
		ownerFields, relatedFields := db.Fields(m.owner.Type()), db.Fields(m.of.Type())
		local := slices.IndexFunc(ownerFields, func(f db.Field) bool { return f.Column == relation.LocalKey })
		foreign := slices.IndexFunc(relatedFields, func(f db.Field) bool { return f.Column == relation.ForeignKey })
		if local < 0 || foreign < 0 {
			return []error{fmt.Errorf("its %s relation's keys, %s of %s and %s of %s, aren't both columns: name them with the tag's local_key and foreign_key", relation.Name, relation.LocalKey, m.owner.Type().Name(), relation.ForeignKey, m.of.Type().Name())}
		}
		m.localKey, m.foreign = ownerFields[local].Index, relatedFields[foreign].Index
		m.nullable = m.of.Type().FieldByIndex(m.foreign).Type.Kind() == reflect.Pointer
		m.morphType = relation.MorphType(m.owner.Type())
		if m.morphType.Column != "" {
			morphType := slices.IndexFunc(relatedFields, func(f db.Field) bool { return f.Column == m.morphType.Column })
			if morphType < 0 {
				return []error{fmt.Errorf("its %s relation's type, %s of %s, isn't a column: add the field", relation.Name, m.morphType.Column, m.of.Type().Name())}
			}
			m.morphTypeField = relatedFields[morphType].Index
			m.nullable = m.nullable && m.of.Type().FieldByIndex(m.morphTypeField).Type.Kind() == reflect.Pointer
		}
	}
	target := bind.ActionTarget{Probe: bind.ProbeOfNew(m.of.New()), Model: m.of.Type(), User: m.declared.users.Type()}
	m.headerSet, m.pickers = nil, map[string]bind.Records{}
	seen := map[string]bool{}
	attaches := false
	header := m.header
	if !m.headerDeclared {
		// A has_many_through relation only reads, so its default header creates nothing.
		if m.isThrough() {
			header = nil
		}
		header = append(slices.Clone(header), m.defaultTransfers()...)
	}
	owners := bind.ActionTarget{Probe: probe, Model: m.owner.Type(), User: target.User}
	for _, item := range header {
		bound, err := item.BindAction(target)
		// Whatever isn't the manager's own runs on the owner, which may be of the related records' model.
		if err != nil || bound.Action != nil && bound.Action.Builtin == bind.BuiltinNone {
			onOwner, ownerErr := item.BindAction(owners)
			switch {
			case ownerErr == nil:
				if onOwner.Action != nil {
					onOwner.Action.OnOwner = onOwner.Action.Builtin == bind.BuiltinNone
					m.declared.askGrants(onOwner)
				}
				bound, err = onOwner, nil
			case err == nil:
				err = ownerErr
			}
		}
		if err != nil {
			problems = append(problems, callsite.Within("its header actions", err))
			continue
		}
		if bound.Action == nil {
			problems = append(problems, errors.New("its header has a group of actions: a relation manager's header shows each of its actions beside the others, so take them out of the group"))
			continue
		}
		action := bound.Action
		name := action.Schema.Name
		if seen[name] {
			problems = append(problems, action.Site.At(fmt.Errorf("its header holds the %s action twice: show it once", name)))
		}
		seen[name] = true
		switch action.Builtin {
		case bind.BuiltinCreate:
			if action.Create != nil {
				m.declared.lifecycle.createRecord = action.Create
			}
			if m.isThrough() && m.declared.lifecycle.createRecord == nil {
				problems = append(problems, action.Site.At(fmt.Errorf("its %s action creates through the %s relation, a has_many_through, which only reads: give the action its own create with CreateFunc, or the manager a CreateRecordFunc, or leave the action out of HeaderActions", name, relation.Name)))
				continue
			}
		case bind.BuiltinExport:
			if m.declared.exporter == nil {
				problems = append(problems, action.Site.At(fmt.Errorf("its header holds the %s action, but the manager has no export: give it one with Export", name)))
				continue
			}
		case bind.BuiltinImport:
			if m.declared.importer == nil {
				problems = append(problems, action.Site.At(fmt.Errorf("its header holds the %s action, but the manager has no import: give it one with Import", name)))
				continue
			}
		case bind.BuiltinAttach, bind.BuiltinAssociate:
			if problem := m.linkProblem(action.Builtin); problem != nil {
				problems = append(problems, action.Site.At(problem))
				continue
			}
			records, err := m.picker(action.Picker)
			if err != nil {
				problems = append(problems, action.Site.At(callsite.Within("its "+name+" action", err)))
				continue
			}
			m.pickers[name] = records
			attaches = attaches || action.Builtin == bind.BuiltinAttach
		default:
			if action.OnOwner && action.Kind != bind.ActionPage && action.Kind != bind.ActionBulk && action.Schema.ResourceAction == nil {
				break
			}
			problems = append(problems, action.Site.At(fmt.Errorf("its header holds the %s action: a relation manager's header takes action.NewCreateAction, action.NewAttachAction, action.NewAssociateAction, action.NewExportAction, action.NewImportAction and a record action or an action.NewURLAction over the owner, a %s", name, m.owner.Type().Name())))
			continue
		}
		m.headerSet = append(m.headerSet, bound)
	}
	offered := map[bind.Builtin]bool{}
	for _, action := range bind.Actions(m.headerSet) {
		offered[action.Builtin] = true
	}
	for _, action := range m.rowActions() {
		if action.Builtin == bind.BuiltinDetach || action.Builtin == bind.BuiltinDissociate {
			if problem := m.linkProblem(action.Builtin); problem != nil {
				problems = append(problems, problem)
				continue
			}
			offered[action.Builtin] = true
		}
	}
	m.links = nil
	for _, link := range []bind.Builtin{bind.BuiltinAttach, bind.BuiltinAssociate, bind.BuiltinDetach, bind.BuiltinDissociate} {
		if offered[link] {
			m.links = append(m.links, string(link))
		}
	}
	if m.joinForm != nil {
		problems = append(problems, m.resolveJoinForm(attaches)...)
	}

	return problems
}

// joins reports whether the relation links its records through a join table, as a belongs_to_many, a morph_to_many
// and a morphed_by_many do.
func (m *relationManager) joins() bool {
	return slices.Contains([]string{"belongs_to_many", "morph_to_many", "morphed_by_many"}, m.resolved.Kind)
}

// isThrough reports whether the relation reaches its records through another model's, which only reads.
func (m *relationManager) isThrough() bool {
	return m.resolved.Kind == "has_many_through"
}

func (m *relationManager) resolveJoinForm(attaches bool) []error {
	if !m.joins() {
		return []error{fmt.Errorf("its JoinRowForm writes a join row, which the %s relation, a %s, has none of: remove it", m.resolved.Name, m.resolved.Kind)}
	}
	if m.joinRow.Kind() != reflect.Struct {
		return []error{fmt.Errorf("its JoinRowForm lays out a %s: take a struct with a field for each column of the join table that it writes", m.joinRow)}
	}
	form, err := m.joinForm()
	if err != nil {
		return []error{callsite.Within("its JoinRowForm", err)}
	}
	m.joinFields = form
	var problems []error
	if !attaches {
		problems = append(problems, fmt.Errorf("its JoinRowForm shows in the attach modal, which its header doesn't hold: add action.NewAttachAction to HeaderActions"))
	}
	for path, input := range bind.FieldsOf(form.Inputs, "") {
		switch {
		case path == linkedField:
			problems = append(problems, input.Site.At(fmt.Errorf("its JoinRowForm writes %s, which the attach modal's select of records sends: rename the join row's column", path)))
		case input.Unique:
			problems = append(problems, input.Site.At(fmt.Errorf("its JoinRowForm checks %s with Unique, which a join row can't take: give the join table a unique index", path)))
		case input.StateUpdated != nil:
			problems = append(problems, input.Site.At(fmt.Errorf("its JoinRowForm runs the AfterStateUpdated of %s, which the attach modal doesn't send its state for: remove it", path)))
		case upload.TakesUploads(input):
			problems = append(problems, input.Site.At(fmt.Errorf("its JoinRowForm has %s, a file field, which the attach modal doesn't upload: take it out, and keep the file on the related record", path)))
		case input.Related != nil || input.Morph != nil:
			problems = append(problems, input.Site.At(fmt.Errorf("its JoinRowForm has %s as a relationship select, whose records no resource of the join row scopes: give it Options", path)))
		case input.Options != nil || input.SearchResults:
			problems = append(problems, input.Site.At(fmt.Errorf("its JoinRowForm has %s load its options from the server, which the attach modal doesn't serve: give it Options", path)))
		}
	}
	if problem := bind.FormActionsProblem(form.Actions, "its JoinRowForm"); problem != nil {
		problems = append(problems, problem)
	}

	return append(problems, narrowingProblems(form.Inputs, m.declared.users.Type())...)
}

// The table's join-row columns read the join row that the relation links each record by, of the type that the attach writes.
func (m *relationManager) joinColumnProblems(columns []bind.JoinRowColumn) []error {
	if len(columns) == 0 {
		return nil
	}
	if !m.joins() {
		return []error{fmt.Errorf("its table shows the %s column of a join row, which the %s relation, a %s, has none of: show a column of %s", columns[0].Field.Column, m.resolved.Name, m.resolved.Kind, m.of.Type().Name())}
	}
	row := columns[0].Row
	if m.joinRow != nil {
		row = m.joinRow
	}
	related := map[string]bool{}
	for _, field := range db.Fields(m.of.Type()) {
		related[field.Column] = true
	}
	var problems []error
	for _, column := range columns {
		name := column.Field.Column
		if column.Row != row {
			problems = append(problems, fmt.Errorf("its table's %s column reads the join row %s, but the manager's join row is %s: read every join-row column, and lay out JoinRowForm, over one struct", name, column.Row.Name(), row.Name()))
		}
		if related[name] {
			problems = append(problems, fmt.Errorf("its table's %s column reads the join row, but %s has a column of that name too, which the row shows in its place: rename the join row's column", name, m.of.Type().Name()))
		}
	}

	return problems
}

// joinRowField is the name under which a manager's form holds the fields of its join row, which no field of the form
// may take.
const joinRowField = "join_row"

// addJoinRow gives the form of inner, the manager's resource, the fields of the join row, in a group that its edit and
// View modals show beside the related record's own, so that the fields' rules and access decide what reaches it.
func (m *relationManager) addJoinRow(inner *resource) error {
	if m.joinRow == nil || m.joinFields.Inputs == nil {
		return nil
	}
	if slices.ContainsFunc(inner.resolved.inputs, func(input bind.Input) bool { return input.Field.Column == joinRowField }) {
		return fmt.Errorf("its form has the field %s, under which it edits the join row: rename the field", joinRowField)
	}
	label := m.joinRow.Name()
	inner.resolved.inputs = append(inner.resolved.inputs, bind.Input{
		Field:     bind.Field{Column: joinRowField, Type: reflect.TypeFor[any]()},
		Label:     label,
		Attribute: str.LowerFirst(label),
		HiddenOn:  []schema.Operation{schema.OperationCreate},
		Unwritten: []schema.Operation{schema.OperationCreate},
		Items:     &bind.Items{One: true, Kinds: []bind.ItemKind{{Inputs: m.joinFields.Inputs}}},
		Wire:      reflect.TypeFor[any](),
		JoinRow:   true,
	})
	group, err := schema.ComponentOf(schema.BuiltinComponent{Group: &schema.Group{
		Visibility:   schema.Visibility{HiddenOn: []schema.Operation{schema.OperationCreate}},
		Columns:      new(m.joinFields.Schema.Columns),
		Children:     m.joinFields.Schema.Components,
		Relationship: &schema.LayoutRelationship{Name: joinRowField, Label: label},
	}})
	if err != nil {
		return err
	}
	inner.resolved.declared.Form.Components = append(inner.resolved.declared.Form.Components, group)

	return nil
}

// The join rows that link owner to the records whose keys are keys, each a row, by the key's text.
func (m *relationManager) readJoinRows(ctx context.Context, owner any, row reflect.Type, keys []any) (map[string]reflect.Value, error) {
	relation := m.resolved
	columns := []string{relation.JoinTable + "." + relation.RelatedColumn + " as halogen_key"}
	for _, field := range db.Fields(row) {
		columns = append(columns, relation.JoinTable+"."+field.Column+" as halogen_row_"+field.Column)
	}
	scanned := reflect.New(reflect.SliceOf(reflect.StructOf([]reflect.StructField{
		{Name: "Key", Type: reflect.TypeOf(keys[0]), Tag: `db:"halogen_key"`},
		{Name: "Row", Type: row, Tag: `db:"halogen_row,embed"`},
	})))
	ownerKey := reflect.ValueOf(owner).Elem().FieldByIndex(m.ownerKey).Interface()
	query := db.Table(relation.JoinTable).
		Select(columns...).
		Where(relation.ParentColumn, "=", ownerKey).
		WhereIn(relation.RelatedColumn, keys)
	// A polymorphic join table holds the rows of every model that the relation links.
	if morph := relation.MorphType(m.owner.Type()); morph.Column != "" {
		query = query.Where(relation.JoinTable+"."+morph.Column, "=", morph.Name)
	}
	err := query.GetInto(ctx, scanned.Interface())
	if err != nil {
		return nil, err
	}
	found := map[string]reflect.Value{}
	for i := range scanned.Elem().Len() {
		item := scanned.Elem().Index(i)
		found[fmt.Sprint(item.Field(0).Interface())] = item.Field(1)
	}

	return found, nil
}

// What the attach modal's join-row fields hold, by their columns.
func (m *relationManager) joinValues(ctx context.Context, sent map[string]jsontext.Value) (db.Values, error) {
	row := reflect.New(m.joinRow)
	checked, err := validate.Check(ctx, validate.Form{Inputs: m.joinFields.Inputs, Operation: schema.OperationCreate, Values: sent})
	if err == nil {
		err = checked.Into(row.Interface())
	}
	if err != nil {
		return nil, err
	}
	values := db.Values{}
	for _, input := range checked.Fields() {
		values[input.Field.Column] = row.Elem().FieldByIndex(input.Field.Index).Interface()
	}

	return values, nil
}

// The join row's fields as the request's user sees them.
func (m *relationManager) joinSchema(ctx context.Context) ([]schema.Component, error) {
	form := m.joinFields.Schema
	if len(m.joinFields.Adjustments) > 0 {
		adjusted, err := bind.ResolveAdjustments(ctx, m.joinFields.Adjustments)
		if err != nil {
			return nil, err
		}
		if form, err = adjusted.Form(form); err != nil {
			return nil, err
		}
	}
	access, err := bind.ResolveAccess(ctx, m.joinFields.Inputs)
	if err != nil {
		return nil, err
	}

	return access.Form(form).Components, nil
}

// The export and the import that the toolbar doesn't show.
func (m *relationManager) defaultTransfers() []action.Item {
	var items []action.Item
	toolbar := m.placedActions(placeToolbar)
	for _, builtin := range []bind.Builtin{bind.BuiltinExport, bind.BuiltinImport} {
		if builtin == bind.BuiltinExport && m.declared.exporter == nil || builtin == bind.BuiltinImport && m.declared.importer == nil ||
			slices.ContainsFunc(toolbar, func(action *bind.Action) bool { return action.Builtin == builtin }) {
			continue
		}
		items = append(items, builtinItem(builtin))
	}

	return items
}

type builtinItem bind.Builtin

func (b builtinItem) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: bind.NewBuiltinAction(bind.Builtin(b), bind.ActionPage)}, nil
}

func (m *relationManager) unbound(related *resource) *resource {
	return m.bound[related]
}

func (m *relationManager) hasTransfers() bool {
	return m.declared.exporter != nil || m.declared.importer != nil
}

func (m *relationManager) transferDisks() [][2]string {
	var disks [][2]string
	for _, inner := range m.bound {
		if inner.resolved.export != nil && inner.resolved.export.Disk != "" {
			disks = append(disks, [2]string{"the " + m.resolved.Name + " relation manager's export file disk", inner.resolved.export.Disk})
		}
		if inner.resolved.imports != nil && inner.resolved.imports.Disk != "" {
			disks = append(disks, [2]string{"the " + m.resolved.Name + " relation manager's import file disk", inner.resolved.imports.Disk})
		}
		break
	}

	return disks
}

// The checks that depend on the relation read the actions bound over R.
func (m *relationManager) rowActions() []*bind.Action {
	return append(m.placedActions(placeRecord), m.placedActions(placeToolbar)...)
}

func (m *relationManager) placedActions(place actionPlace) []*bind.Action {
	if !m.declared.actions.set[place] {
		return nil
	}
	target := bind.ActionTarget{Probe: bind.ProbeOfNew(m.of.New()), Model: m.of.Type(), User: m.declared.users.Type()}
	var actions []*bind.Action
	for _, item := range m.declared.actions.declared[place] {
		if bound, err := item.BindAction(target); err == nil {
			actions = append(actions, bind.Actions([]bind.ActionItem{bound})...)
		}
	}

	return actions
}

// Attach and Detach need a join table, Associate and Dissociate a has_one, a has_many or a morph_many whose key may be
// NULL, and a has_many_through links nothing.
func (m *relationManager) linkProblem(builtin bind.Builtin) error {
	relation := m.resolved
	if m.isThrough() {
		return fmt.Errorf("its %s action links records to the owner, but the %s relation, a has_many_through, only reads: remove it", builtin, relation.Name)
	}
	switch builtin {
	case bind.BuiltinAttach, bind.BuiltinDetach:
		if !m.joins() {
			return fmt.Errorf("its %s action links through a join table, which the %s relation, a %s, has none of: use action.New%sAction", builtin, relation.Name, relation.Kind, map[bind.Builtin]string{bind.BuiltinAttach: "Associate", bind.BuiltinDetach: "Dissociate"}[builtin])
		}
	case bind.BuiltinAssociate, bind.BuiltinDissociate:
		if m.joins() {
			return fmt.Errorf("its %s action sets a foreign key, which the %s relation, a %s, has none of: use action.New%sAction", builtin, relation.Name, relation.Kind, map[bind.Builtin]string{bind.BuiltinAssociate: "Attach", bind.BuiltinDissociate: "Detach"}[builtin])
		}
		if builtin == bind.BuiltinDissociate && !m.nullable {
			if m.morphType.Column != "" {
				return fmt.Errorf("it can't dissociate a record: its columns %s and %s hold no NULL. Make both of %s's fields pointers, or remove action.NewDissociateAction and action.NewDissociateBulkAction", m.morphType.Column, relation.ForeignKey, m.of.Type().Name())
			}
			return fmt.Errorf("it can't dissociate a record: its foreign key %s holds no NULL. Make %s's field a pointer, or remove action.NewDissociateAction and action.NewDissociateBulkAction", relation.ForeignKey, m.of.Type().Name())
		}
	}

	return nil
}

func (m *relationManager) picker(picked *bind.Picker) (bind.Records, error) {
	if m.declared.title == nil {
		return bind.Records{}, fmt.Errorf("it picks records by their title: name the column with the manager's RecordTitleAttribute")
	}
	field, err := m.declared.title(bind.ProbeOfNew(m.of.New()))
	if err != nil {
		return bind.Records{}, callsite.Within("its record title attribute", err)
	}
	title := field.Column
	choices := bind.Choices{Model: m.of, Title: title, Search: picked.Search.Names}
	if err := picked.Search.Check(m.of.Type()); err != nil {
		return bind.Records{}, callsite.Within("its SearchColumns", err)
	}
	if err := picked.Narrowed.CheckRelated("its", "the manager's", m.of.Type()); err != nil {
		return bind.Records{}, err
	}
	if user := picked.Narrowed.User(); user != nil && user != m.declared.users.Type() {
		return bind.Records{}, fmt.Errorf("its QueryFunc narrows the records for a *%s, but the panel's users are %s: take a *%[2]s", user.Name(), m.declared.users.Type().Name())
	}
	if picked.Narrowed.IsSet() {
		choices.Narrow = picked.Narrowed.Apply
	}

	return bind.NewRecords(choices)
}

func (m *relationManager) boot(related *resource) error {
	if err := m.resolve(); err != nil {
		return err
	}
	if m.nested != nil {
		return m.bootNested(related)
	}
	if related.model != m.of || related.users != m.declared.users {
		return fmt.Errorf("its related records' resource, %s, isn't a halogen.Resource[%s, %s], whose policy and scope the manager keeps to", related.Labels().Slug, m.of.Type().Name(), m.declared.users.Type().Name())
	}
	if _, ok := m.bound[related]; ok {
		return nil
	}
	inner := *m.declared
	inner.labels, inner.activitySource = related.labels, related
	inner.pluralSet, inner.navigationSet = related.pluralSet, related.navigationSet
	inner.policy, inner.trash = related.policy, related.trash
	inner.narrowed = related.narrowed
	inner.owner, inner.shared = related.owner, related.shared
	inner.version, inner.withoutVersionCheck = related.version, related.withoutVersionCheck
	if inner.lifecycle.replacedDelete == nil {
		inner.lifecycle.replacedDelete = related.lifecycle.replacedDelete
	}
	inner.managed = true
	// It resolves its own declaration, under the related resource's tenant through its parent.
	inner.resolved = resolution{self: related, parentKeys: related.resolved.parentKeys}
	if err := inner.boot(); err != nil {
		return err
	}
	problems := append([]error{inner.managedProblems(), inner.managedLazyProblem(), m.addJoinRow(&inner)}, m.joinColumnProblems(inner.resolved.list.JoinRows)...)
	if err := errors.Join(problems...); err != nil {
		return err
	}
	m.labelCreate(inner.labels)
	m.bound[related] = &inner

	return nil
}

// A Create whose definition sets no label says "New <model label>", in the request's locale.
func (m *relationManager) labelCreate(labels Labels) {
	for _, item := range m.headerSet {
		if item.Action.Builtin == bind.BuiltinCreate && item.Action.LabelKey != "" {
			item.Action.LabelKey, item.Action.LabelFunc = "", func(ctx context.Context) string {
				return translate(ctx, "resources.actions.new", map[string]string{"label": labels.In(ctx).ModelLabel})
			}
		}
	}
}

func (m *relationManager) bind(related *resource, owner any) (*resource, error) {
	inner, ok := m.bound[related]
	if !ok {
		return nil, fmt.Errorf("halogen: the %s relation manager isn't booted with the %s resource", m.name(), related.Labels().Slug)
	}
	if m.nested != nil {
		bound, err := inner.boundUnder(owner)
		if err != nil {
			return nil, err
		}
		bound.withoutTrashedFilter()
		return bound, nil
	}
	bound := *inner
	bound.relation = m.binding(owner)
	if related.nested != nil {
		var err error
		if bound.relation.underParents, err = related.nested.managedBy(owner); err != nil {
			return nil, err
		}
	}

	return &bound, nil
}

func (m *relationManager) binding(owner any) *relationBinding {
	name := m.resolved.Name
	binding := &relationBinding{
		related: func() rows.Rows { return m.related(owner, name) },
		pickers: m.pickers,
	}
	switch {
	case m.isThrough():
	case !m.joins():
		local := reflect.ValueOf(owner).Elem().FieldByIndex(m.localKey).Interface()
		foreign, morph := m.resolved.ForeignKey, m.morphType
		binding.fill = func(record any) error {
			value := reflect.ValueOf(record).Elem()
			if morph.Column != "" {
				if err := setField(value.FieldByIndex(m.morphTypeField), morph.Name); err != nil {
					return err
				}
			}
			return setField(value.FieldByIndex(m.foreign), local)
		}
		// A morph_many relation's records point at the owner by its type and its key.
		linked, cleared := db.Values{foreign: local}, db.Values{foreign: nil}
		if morph.Column != "" {
			linked[morph.Column], cleared[morph.Column] = morph.Name, nil
		}
		binding.associate = func(ctx context.Context, record any) error {
			return m.of.Update(ctx, record, linked)
		}
		binding.dissociate = func(ctx context.Context, record any) error {
			return m.of.Update(ctx, record, cleared)
		}
	default:
		binding.created = func(ctx context.Context, key any) error {
			return m.owner.AttachTo(ctx, owner, name, key)
		}
		binding.attach = binding.created
		binding.attachJoined = func(ctx context.Context, key any, values db.Values) error {
			return m.owner.AttachWith(ctx, owner, name, key, values)
		}
		binding.detach = func(ctx context.Context, key any) error {
			return m.owner.DetachFrom(ctx, owner, name, key)
		}
		binding.joinRows = func(ctx context.Context, row reflect.Type, keys []any) (map[string]reflect.Value, error) {
			return m.readJoinRows(ctx, owner, row, keys)
		}
		binding.joinRow = m.joinRow
		binding.updateJoined = func(ctx context.Context, key any, values db.Values) error {
			return m.owner.UpdateJoinRow(ctx, owner, name, key, values)
		}
	}

	return binding
}

type relationBinding struct {
	related func() rows.Rows
	// Set over a nested resource, by its managedBy.
	underParents func(ctx context.Context, query rows.Rows) rows.Rows
	// Runs before a create inserts the record, and created after it.
	fill                  func(record any) error
	created               func(ctx context.Context, key any) error
	attach, detach        func(ctx context.Context, key any) error
	associate, dissociate func(ctx context.Context, record any) error
	pickers               map[string]bind.Records

	// An attach with the values of the join row's columns, and the join rows of the records whose keys are keys.
	attachJoined func(ctx context.Context, key any, values db.Values) error
	joinRows     func(ctx context.Context, row reflect.Type, keys []any) (map[string]reflect.Value, error)
	// The join row that the manager's form edits beside each record, nil for a relation without one, and its update.
	joinRow      reflect.Type
	updateJoined func(ctx context.Context, key any, values db.Values) error
	// Its export's and import's routes and files name it.
	at origin
}

// RelationGroup is a tab of a record's page that holds several relation
// managers, one under the other.
type RelationGroup struct {
	name     string
	label    string
	labelKey *i18n.Label
	icon     schema.Icon
	managers []RelationManagerItem
}

// NewRelationGroup returns a tab that says label, named for its words in en
// in kebab case by the contract's naming rule, as "Writing work" is
// writing-work, holding managers.
func NewRelationGroup[T i18n.Words](label T, managers ...RelationManagerItem) *RelationGroup {
	words, key := messages.WordsOf(label)

	return &RelationGroup{name: names.Kebab(words), label: words, labelKey: key, managers: managers}
}

func (g *RelationGroup) labelIn(ctx context.Context) string {
	if g.labelKey != nil {
		return g.labelKey.Message(ctx)
	}

	return g.label
}

// Icon sets the icon before the text of the group's tab.
func (g *RelationGroup) Icon(icon schema.Icon) *RelationGroup {
	g.icon = icon

	return g
}

func (g *RelationGroup) registered() []registeredManager {
	var registered []registeredManager
	for _, item := range g.managers {
		for _, entry := range item.registered() {
			entry.group = g
			registered = append(registered, entry)
		}
	}

	return registered
}

// RelationManagerItem is a relation manager of a resource's record pages,
// a *RelationManager, or a *RelationGroup of them.
type RelationManagerItem interface {
	registered() []registeredManager
}

type registeredManager struct {
	manager *relationManager
	group   *RelationGroup
}

// RelationManagers sets the relation managers under the resource's edit and
// View pages: one shows as a section, and several as tabs, which the URL's
// relation, such as ?relation=posts, opens. A *RelationGroup puts several in
// one tab.
func (r *Resource[M, U]) RelationManagers(items ...RelationManagerItem) *Resource[M, U] {
	r.engine.managers = nil
	for _, item := range items {
		r.engine.managers = append(r.engine.managers, item.registered()...)
	}

	return r
}

// CombineRelationManagersWithFormTabs shows the record's form as the first
// of the managers' tabs, in one row.
func (r *Resource[M, U]) CombineRelationManagersWithFormTabs() *Resource[M, U] {
	r.engine.combineManagers = true

	return r
}

func (r *resource) relationManagers() []registeredManager {
	return r.withRelationPages(r.managers)
}

func (r *resource) isCombinedWithFormTabs() bool {
	return r.combineManagers
}

func (r *resource) managerProblems() []error {
	var problems []error
	names := map[string]bool{}
	for _, entry := range r.relationManagers() {
		manager := entry.manager
		if manager.nested != nil && manager.nested.parent() != r {
			problems = append(problems, manager.site.At(fmt.Errorf("its relation manager over the %s resource lists records that don't nest under it: nest that resource with ParentResource(%s, ..)", manager.nested.labels.Slug, r.labels.Slug)))
			continue
		}
		if manager.ownerModel() != r.model.Type() {
			problems = append(problems, manager.site.At(fmt.Errorf("a relation manager of %s's relation is among its managers, which are %s's", manager.ownerModel().Name(), r.model.Type().Name())))
			continue
		}
		if manager.user() != r.users.Type() {
			problems = append(problems, manager.site.At(fmt.Errorf("a relation manager is for the users of type %s, but the resource's are %s", manager.user().Name(), r.users.Type().Name())))
			continue
		}
		if err := manager.resolve(); err != nil {
			problems = append(problems, manager.site.At(callsite.Within("a relation manager", err)))
			continue
		}
		if names[manager.name()] {
			problems = append(problems, manager.site.At(fmt.Errorf("the relation manager of %s is added twice: add it once", manager.name())))
		}
		names[manager.name()] = true
	}

	return problems
}

// A record that the owner is related to already is left out.
func (r *resource) linkBase(ctx context.Context) rows.Rows {
	return r.untrashed(r.scope(ctx)).WhereNotIn(r.resolved.keyColumn, r.relation.related().Select(r.resolved.keyColumn))
}

func (r *resource) linkable(ctx context.Context, action *bind.Action, search string) ([]schema.SelectOption, error) {
	records := r.relation.pickers[action.Schema.Name]

	return records.Options(ctx, bind.OptionsQuery{Base: r.linkBase(ctx), Trigrams: cmp.Or(r.activitySource, r).resolved.list.Trigrams(), Search: search})
}

func (r *resource) lockLinkable(ctx context.Context, action *bind.Action, key string) (any, error) {
	return r.findLinkable(ctx, action, key, func(query rows.Rows) rows.Rows { return query.LockForUpdate() })
}

// linkableRouteKeys are the route keys of the records that a link takes by keys.
func (r *resource) linkableRouteKeys(ctx context.Context, action *bind.Action, keys []string) ([]string, error) {
	routeKeys := make([]string, len(keys))
	for i, key := range keys {
		record, err := r.findLinkable(ctx, action, key, func(query rows.Rows) rows.Rows { return query })
		if err != nil {
			return nil, err
		}
		if record == nil {
			return nil, under("keys", invalidRecord(ctx))
		}
		if routeKeys[i], err = r.routeKeyOf(record); err != nil {
			return nil, err
		}
	}

	return routeKeys, nil
}

func (r *resource) findLinkable(ctx context.Context, action *bind.Action, key string, read func(rows.Rows) rows.Rows) (any, error) {
	records := r.relation.pickers[action.Schema.Name]
	keys, err := records.Parse([]string{key})
	if err != nil {
		return nil, nil
	}
	base := r.linkBase(ctx)
	if records.Holds != nil {
		holds, err := records.Holds(ctx, base, keys)
		if err != nil || !holds {
			return nil, err
		}
	}
	record, err := read(r.linkBase(ctx).Where(r.resolved.keyColumn, "=", keys[0])).First(ctx)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}

	return record, nil
}

// joined, the values of the join row's columns, is nil for an attach without a JoinRowForm.
func (r *resource) linkRecord(ctx context.Context, builtin bind.Builtin, record any, joined db.Values) error {
	switch builtin {
	case bind.BuiltinAttach:
		key, err := model.RouteKey(record, r.resolved.keyColumn)
		if err != nil {
			return err
		}
		if joined != nil {
			return r.relation.attachJoined(ctx, key, joined)
		}
		return r.relation.attach(ctx, key)
	case bind.BuiltinAssociate:
		return r.relation.associate(ctx, record)
	}

	return fmt.Errorf("halogen: %s links no record", builtin)
}

// The record itself stays.
func (r *resource) unlink(ctx context.Context, builtin bind.Builtin, record any) error {
	switch builtin {
	case bind.BuiltinDetach:
		key, err := model.RouteKey(record, r.resolved.keyColumn)
		if err != nil {
			return err
		}
		return r.relation.detach(ctx, key)
	case bind.BuiltinDissociate:
		return r.relation.dissociate(ctx, record)
	}

	return fmt.Errorf("halogen: %s unlinks no record", builtin)
}

// The join-row columns of each of items, in their order, which a manager's page shows beside the records' own: null for
// a record that no join row links.
func (r *resource) joinRowsOf(ctx context.Context, columns []bind.JoinRowColumn, items []any) ([]schema.ResourceRecord, error) {
	if len(columns) == 0 || len(items) == 0 || r.relation == nil || r.relation.joinRows == nil {
		return nil, nil
	}
	keys := make([]any, len(items))
	for i, item := range items {
		key, err := model.RouteKey(item, r.resolved.keyColumn)
		if err != nil {
			return nil, err
		}
		keys[i] = key
	}
	found, err := r.relation.joinRows(ctx, columns[0].Row, keys)
	if err != nil {
		return nil, err
	}
	joined := make([]schema.ResourceRecord, len(items))
	for i, key := range keys {
		row, ok := found[fmt.Sprint(key)]
		joined[i] = schema.ResourceRecord{}
		for _, column := range columns {
			value := jsontext.Value("null")
			if ok {
				if value, err = json.Marshal(row.FieldByIndex(column.Field.Index).Interface()); err != nil {
					return nil, fmt.Errorf("halogen: the join row's %s column: %w", column.Field.Column, err)
				}
			}
			joined[i][column.Field.Column] = value
		}
	}

	return joined, nil
}
