package halogen

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// RelationManager is the table of the records of one relation of an owner
// model O, under the owner's edit and View pages: its related records of
// type R, with the manager's own form and table, which create and edit them
// in modals. The panel's resource of R bounds what it reads and writes:
// its policy authorizes each read and write, and its scope, tenant and
// QueryFunc included, narrows the records, so a manager reaches no record
// that the related resource doesn't. The owner's edit page needs its own
// policy's Update, and its View page its View, whose managers only read.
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
	visible  func(owner any) bool
	header   []action.Item
	// Set once HeaderActions replaced the header's default.
	headerDeclared bool

	// What the panel resolves, once for each resource of R it binds to.
	booted    bool
	bootErr   error
	resolved  bind.Relation
	localKey  []int
	foreign   []int
	nullable  bool
	headerSet []bind.ActionItem
	pickers   map[string]bind.Records
	bound     map[*resource]*resource
}

// NewRelationManager returns the manager of relation, the owner's field of
// a has_many or belongs_to_many relationship, labelled with the
// relationship's name as a headline, such as "Reviewed Posts". Its header
// creates a record, and its rows edit and delete one, unless it sets its own
// actions.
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

// Title sets the text of the manager's tab and heading: words, or a
// catalog's label, which reads in the request's locale.
func (m *RelationManager[O, R, U]) Title[T i18n.Words](title T) *RelationManager[O, R, U] {
	m.engine.title, m.engine.titleKey = i18n.WordsOf(title)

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

// BadgeFunc shows the badge that badge gives for the owner on the manager's
// tab, such as how many related records await something, or none for nil.
// The page loads the badges after it shows, so a badge that counts holds up
// no visit; badge reads the owner's records itself, outside the related
// resource's scope, so it narrows its own query as the scope would.
func (m *RelationManager[O, R, U]) BadgeFunc(badge func(ctx context.Context, owner *O) (*schema.NavigationBadge, error)) *RelationManager[O, R, U] {
	m.engine.badge = readOver(badge)

	return m
}

// VisibleFunc shows the manager only on the owners that visible accepts,
// such as the staff who write: a hidden manager's tab is absent, and its
// endpoints answer 404.
func (m *RelationManager[O, R, U]) VisibleFunc(visible func(owner *O) bool) *RelationManager[O, R, U] {
	m.engine.visible = valueOver(visible)

	return m
}

// RecordTitleAttribute names the column that titles a related record, which
// Attach and Associate search and show their choices by.
func (m *RelationManager[O, R, U]) RecordTitleAttribute[V any](field func(p *R) *V) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).RecordTitleAttribute(field)

	return m
}

// Form sets the form of the manager's create and edit modals, over a probe
// of R.
func (m *RelationManager[O, R, U]) Form[F FormSchema](build func(p *R) F) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).Form(build)

	return m
}

// FormWithExtra sets the manager's form with fields that no column of R
// stores, as a resource's FormWithExtra does, which the manager's hooks read
// with form.Extra.
func (m *RelationManager[O, R, U]) FormWithExtra[I any, F FormSchema](build func(p *R, in *I) F) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).FormWithExtra(build)

	return m
}

// Table sets the manager's table, over a probe of R.
func (m *RelationManager[O, R, U]) Table[T TableSchema](build func(p *R) T) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).Table(build)

	return m
}

// RulesFunc adds the rules that rules returns, for the user and the record,
// to the field of the manager's form that writes field's column, as a
// resource's RulesFunc does.
func (m *RelationManager[O, R, U]) RulesFunc[V any](field func(p *R) *V, rules func(ctx context.Context, record *R) ([]validation.Rule, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).RulesFunc(field, rules)

	return m
}

// FormLockedFunc locks the manager's edit modal on the related records that
// locked gives a reason for, as a resource's FormLockedFunc locks its edit
// page.
func (m *RelationManager[O, R, U]) FormLockedFunc(locked func(ctx context.Context, record *R) (string, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).FormLockedFunc(locked)

	return m
}

// MutateBeforeFill changes the values that the manager's edit modal starts
// from, as a resource's MutateBeforeFill does.
func (m *RelationManager[O, R, U]) MutateBeforeFill(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).MutateBeforeFill(hook)

	return m
}

// MutateBeforeCreate changes the values that the manager's create modal
// writes, as a resource's MutateBeforeCreate does.
func (m *RelationManager[O, R, U]) MutateBeforeCreate(hook func(ctx context.Context, data *form.FormData[R]) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).MutateBeforeCreate(hook)

	return m
}

// MutateBeforeSave changes the values that the manager's edit modal writes,
// as a resource's MutateBeforeSave does.
func (m *RelationManager[O, R, U]) MutateBeforeSave(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).MutateBeforeSave(hook)

	return m
}

// CreatedNotificationFunc sets the toast of a record that the manager's
// create modal created, or none for nil, in place of the panel's
// "Created".
func (m *RelationManager[O, R, U]) CreatedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).CreatedNotificationFunc(notification)

	return m
}

// SavedNotificationFunc sets the toast of a record that the manager's edit
// modal saved, or none for nil, in place of the panel's "Saved".
func (m *RelationManager[O, R, U]) SavedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).SavedNotificationFunc(notification)

	return m
}

// BeforeCreate sets the hook that runs before the manager creates a related
// record, as a resource's BeforeCreate does. The related resource's own
// hooks don't run on the manager's writes, so an invariant that both keep
// is the hook of each.
func (m *RelationManager[O, R, U]) BeforeCreate(hook func(ctx context.Context) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).BeforeCreate(hook)

	return m
}

// AfterCreate sets the hook that runs once the manager created a related
// record, as a resource's AfterCreate does.
func (m *RelationManager[O, R, U]) AfterCreate(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).AfterCreate(hook)

	return m
}

// BeforeSave sets the hook that runs before the manager saves a related
// record, as a resource's BeforeSave does.
func (m *RelationManager[O, R, U]) BeforeSave(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).BeforeSave(hook)

	return m
}

// AfterSave sets the hook that runs once the manager saved a related
// record, as a resource's AfterSave does.
func (m *RelationManager[O, R, U]) AfterSave(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).AfterSave(hook)

	return m
}

// BeforeDelete sets the hook that runs before the manager deletes a related
// record, as a resource's BeforeDelete does.
func (m *RelationManager[O, R, U]) BeforeDelete(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).BeforeDelete(hook)

	return m
}

// AfterDelete sets the hook that runs once the manager deleted a related
// record, as a resource's AfterDelete does.
func (m *RelationManager[O, R, U]) AfterDelete(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).AfterDelete(hook)

	return m
}

// CreateRecordFunc creates the related record through write in place of the
// model's insert, as a resource's CreateRecordFunc does. write receives the
// record with a has_one or has_many relation's foreign key set, and the
// manager attaches the one that it returns through a belongs_to_many
// relation. The header's action.NewCreateAction with a CreateFunc of its own
// takes that one.
func (m *RelationManager[O, R, U]) CreateRecordFunc(write func(ctx context.Context, record *R) (*R, error)) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).CreateRecordFunc(write)

	return m
}

// SaveRecordFunc saves the related record through write in place of the
// model's update, as a resource's SaveRecordFunc does. The related
// resource's own doesn't replace the manager's saves.
func (m *RelationManager[O, R, U]) SaveRecordFunc(write func(ctx context.Context, record *R, values db.Values) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).SaveRecordFunc(write)

	return m
}

// DeleteRecordFunc deletes the related record through write in place of the
// related resource's delete, its DeleteRecordFunc included.
func (m *RelationManager[O, R, U]) DeleteRecordFunc(write func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).DeleteRecordFunc(write)

	return m
}

// HeaderActions sets the actions of the manager's header, by default
// action.NewCreateAction(): any of it, action.NewAttachAction() for a
// belongs_to_many relation and action.NewAssociateAction() for a has_many
// one.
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
	(&Resource[R, U]{m.engine.declared}).Export(build)

	return m
}

// Import sets the import of records related to the owner, which build
// returns over p, a probe of the related model, as a resource's Import
// does: each row writes through the manager's form, related to the owner,
// under the related resource's policy. The default header shows it after
// Create, and action.NewImportAction() places it in a header of the
// manager's own.
func (m *RelationManager[O, R, U]) Import[I ImportSchema](build func(p *R) I) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).Import(build)

	return m
}

// RecordActions sets the actions of each row, by default a menu of the
// built-in Edit and Delete, which open the manager's form in a modal and
// delete the record: any record action, and action.NewDetachAction() or
// action.NewDissociateAction(), which unlink the record from the owner. An
// action that changes the record needs the related policy's Update beside
// its own Authorize.
func (m *RelationManager[O, R, U]) RecordActions(items ...action.Item) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).RecordActions(items...)

	return m
}

// ToolbarActions sets the bulk actions of the manager's toolbar, by default
// none.
func (m *RelationManager[O, R, U]) ToolbarActions(items ...action.Item) *RelationManager[O, R, U] {
	(&Resource[R, U]{m.engine.declared}).ToolbarActions(items...)

	return m
}

func (m *RelationManager[O, R, U]) registered() []registeredManager {
	return m.engine.registered()
}

func (m *relationManager) registered() []registeredManager {
	return []registeredManager{{manager: m}}
}

func (m *relationManager) name() string {
	return m.resolved.Name
}

func (m *relationManager) ownerModel() reflect.Type {
	return m.owner.Type()
}

func (m *relationManager) relatedModel() reflect.Type {
	return m.of.Type()
}

func (m *relationManager) user() reflect.Type {
	return m.declared.users.Type()
}

func (m *relationManager) tab(ctx context.Context) schema.RelationManagerTab {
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

func (m *relationManager) isVisibleFor(owner any) bool {
	return m.visible == nil || m.visible(owner)
}

func (m *relationManager) badgeFor(ctx context.Context, owner any) (*schema.NavigationBadge, error) {
	return m.badge(ctx, owner)
}

func (m *relationManager) headerActions() []bind.ActionItem {
	return m.headerSet
}

func (m *relationManager) resolve() error {
	if m.booted {
		return m.bootErr
	}
	m.booted = true
	m.bootErr = errors.Join(m.resolveOnce()...)

	return m.bootErr
}

func (m *relationManager) resolveOnce() []error {
	probe := bind.ProbeOf(m.owner.New())
	relation, err := probe.Relation(m.relation(probe.Value()))
	if err != nil {
		return []error{err}
	}
	m.resolved = relation
	if !slices.Contains([]string{"has_one", "has_many", "belongs_to_many"}, relation.Kind) {
		return []error{fmt.Errorf("its %s relation is a %s: a relation manager takes a has_one, a has_many or a belongs_to_many", relation.Name, relation.Kind)}
	}
	var problems []error
	if relation.Kind != "belongs_to_many" {
		ownerFields, relatedFields := db.Fields(m.owner.Type()), db.Fields(m.of.Type())
		local := slices.IndexFunc(ownerFields, func(f db.Field) bool { return f.Column == relation.LocalKey })
		foreign := slices.IndexFunc(relatedFields, func(f db.Field) bool { return f.Column == relation.ForeignKey })
		if local < 0 || foreign < 0 {
			return []error{fmt.Errorf("its %s relation's keys, %s of %s and %s of %s, aren't both columns: name them with the tag's local_key and foreign_key", relation.Name, relation.LocalKey, m.owner.Type().Name(), relation.ForeignKey, m.of.Type().Name())}
		}
		m.localKey, m.foreign = ownerFields[local].Index, relatedFields[foreign].Index
		m.nullable = m.of.Type().FieldByIndex(m.foreign).Type.Kind() == reflect.Pointer
	}
	target := bind.ActionTarget{Probe: bind.ProbeOf(m.of.New()), Model: m.of.Type(), User: m.declared.users.Type()}
	m.headerSet, m.pickers = nil, map[string]bind.Records{}
	seen := map[string]bool{}
	header := m.header
	if !m.headerDeclared {
		header = append(slices.Clone(header), m.defaultTransfers()...)
	}
	for i, item := range header {
		bound, err := item.BindAction(target)
		if err != nil {
			problems = append(problems, fmt.Errorf("its header action %d: %w", i+1, err))
			continue
		}
		if bound.Action == nil {
			problems = append(problems, fmt.Errorf("its header action %d is a group: a relation manager's header takes action.NewCreateAction, action.NewAttachAction and action.NewAssociateAction", i+1))
			continue
		}
		action := bound.Action
		name := action.Schema.Name
		if seen[name] {
			problems = append(problems, fmt.Errorf("its header holds the %s action twice: show it once", name))
		}
		seen[name] = true
		switch action.Builtin {
		case bind.BuiltinCreate:
			if action.Create != nil {
				m.declared.createRecord = action.Create
			}
		case bind.BuiltinExport:
			if m.declared.exporter == nil {
				problems = append(problems, fmt.Errorf("its header holds the %s action, but the manager has no export: give it one with Export", name))
				continue
			}
		case bind.BuiltinImport:
			if m.declared.importer == nil {
				problems = append(problems, fmt.Errorf("its header holds the %s action, but the manager has no import: give it one with Import", name))
				continue
			}
		case bind.BuiltinAttach, bind.BuiltinAssociate:
			if problem := m.linkProblem(action.Builtin); problem != nil {
				problems = append(problems, problem)
				continue
			}
			records, err := m.picker(action.Picker)
			if err != nil {
				problems = append(problems, fmt.Errorf("its %s action: %w", name, err))
				continue
			}
			m.pickers[name] = records
		default:
			problems = append(problems, fmt.Errorf("its header holds the %s action: a relation manager's header takes action.NewCreateAction, action.NewAttachAction, action.NewAssociateAction, action.NewExportAction and action.NewImportAction", name))
			continue
		}
		m.headerSet = append(m.headerSet, bound)
	}
	for _, action := range m.rowActions() {
		if action.Builtin == bind.BuiltinDetach || action.Builtin == bind.BuiltinDissociate {
			if problem := m.linkProblem(action.Builtin); problem != nil {
				problems = append(problems, problem)
			}
		}
	}

	return problems
}

func (m *relationManager) defaultTransfers() []action.Item {
	var items []action.Item
	if m.declared.exporter != nil {
		items = append(items, builtinItem(bind.BuiltinExport))
	}
	if m.declared.importer != nil {
		items = append(items, builtinItem(bind.BuiltinImport))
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
		if inner.export != nil && inner.export.Disk != "" {
			disks = append(disks, [2]string{"the " + m.resolved.Name + " relation manager's export file disk", inner.export.Disk})
		}
		if inner.imports != nil && inner.imports.Disk != "" {
			disks = append(disks, [2]string{"the " + m.resolved.Name + " relation manager's import file disk", inner.imports.Disk})
		}
		break
	}

	return disks
}

// The checks that depend on the relation read the actions bound over R.
func (m *relationManager) rowActions() []*bind.Action {
	target := bind.ActionTarget{Probe: bind.ProbeOf(m.of.New()), Model: m.of.Type(), User: m.declared.users.Type()}
	var actions []*bind.Action
	for _, place := range []actionPlace{placeRecord, placeToolbar} {
		if !m.declared.actions.set[place] {
			continue
		}
		for _, item := range m.declared.actions.declared[place] {
			if bound, err := item.BindAction(target); err == nil {
				actions = append(actions, bind.Actions([]bind.ActionItem{bound})...)
			}
		}
	}

	return actions
}

// Attach and Detach need a belongs_to_many, Associate and Dissociate a has_one or a has_many whose key may be NULL.
func (m *relationManager) linkProblem(builtin bind.Builtin) error {
	relation := m.resolved
	switch builtin {
	case bind.BuiltinAttach, bind.BuiltinDetach:
		if relation.Kind != "belongs_to_many" {
			return fmt.Errorf("its %s action links through a join table, which the %s relation, a %s, has none of: use action.New%sAction", builtin, relation.Name, relation.Kind, map[bind.Builtin]string{bind.BuiltinAttach: "Associate", bind.BuiltinDetach: "Dissociate"}[builtin])
		}
	case bind.BuiltinAssociate, bind.BuiltinDissociate:
		if relation.Kind == "belongs_to_many" {
			return fmt.Errorf("its %s action sets a foreign key, which the %s relation, a %s, has none of: use action.New%sAction", builtin, relation.Name, relation.Kind, map[bind.Builtin]string{bind.BuiltinAssociate: "Attach", bind.BuiltinDissociate: "Detach"}[builtin])
		}
		if builtin == bind.BuiltinDissociate && !m.nullable {
			return fmt.Errorf("it can't dissociate a record: its foreign key %s holds no NULL. Make %s's field a pointer, or remove action.NewDissociateAction and action.NewDissociateBulkAction", m.resolved.ForeignKey, m.of.Type().Name())
		}
	}

	return nil
}

func (m *relationManager) picker(picked *bind.Picker) (bind.Records, error) {
	if m.declared.title == nil {
		return bind.Records{}, fmt.Errorf("it picks records by their title: name the column with the manager's RecordTitleAttribute")
	}
	field, err := m.declared.title(bind.ProbeOf(m.of.New()))
	if err != nil {
		return bind.Records{}, fmt.Errorf("its record title attribute: %w", err)
	}
	title := field.Column
	choices := bind.Choices{Model: m.of, Title: title, Search: picked.SearchColumns}
	if picked.Narrow != nil {
		if picked.Related != m.of.Type() {
			return bind.Records{}, fmt.Errorf("its QueryFunc narrows a query of %s, but the manager's records are %s", picked.Related, m.of.Type())
		}
		if picked.User != m.declared.users.Type() {
			return bind.Records{}, fmt.Errorf("its QueryFunc narrows the records for a *%s, but the panel's users are %s", picked.User.Name(), m.declared.users.Type().Name())
		}
		choices.Narrow = picked.Narrow
	}

	return bind.NewRecords(choices)
}

func (m *relationManager) boot(related *resource) error {
	if err := m.resolve(); err != nil {
		return err
	}
	if related.model != m.of || related.users != m.declared.users {
		return fmt.Errorf("its related records' resource, %s, isn't a halogen.Resource[%s, %s], whose policy and scope the manager keeps to", related.Labels().Slug, m.of.Type().Name(), m.declared.users.Type().Name())
	}
	if _, ok := m.bound[related]; ok {
		return nil
	}
	labels := related.labels
	for _, item := range m.headerSet {
		// A Create whose definition sets no label says "New <model label>",
		// in the request's locale.
		if item.Action.Builtin == bind.BuiltinCreate && item.Action.LabelKey != "" {
			item.Action.LabelKey, item.Action.LabelFunc = "", func(ctx context.Context) string {
				return translate(ctx, "resources.actions.new", map[string]string{"label": labels.In(ctx).ModelLabel})
			}
		}
	}
	inner := *m.declared
	inner.labels, inner.activitySource = related.labels, related
	inner.policy, inner.trash = related.policy, related.trash
	inner.query, inner.parentKeys = related.query, related.parentKeys
	inner.owner, inner.shared = related.owner, related.shared
	inner.version, inner.withoutVersionCheck = related.version, related.withoutVersionCheck
	if inner.replacedDelete == nil {
		inner.replacedDelete = related.replacedDelete
	}
	inner.booted, inner.bootErr, inner.managed = false, nil, true
	if err := inner.boot(); err != nil {
		return err
	}
	problems := []error{inner.managedProblems(), inner.managedLazyProblem()}
	for _, action := range bind.Actions(inner.actions.bound[placeRecord]) {
		// A download's one-time link is a route of the resource's own rows.
		if action.Downloads {
			problems = append(problems, fmt.Errorf("its %s action downloads a file, which a relation manager's rows can't: run it from the related resource's own pages", action.Schema.Name))
		}
	}
	if err := errors.Join(problems...); err != nil {
		return err
	}
	m.bound[related] = &inner

	return nil
}

func (m *relationManager) bind(related *resource, owner any) (*resource, error) {
	inner, ok := m.bound[related]
	if !ok {
		return nil, fmt.Errorf("halogen: the %s relation manager isn't booted with the %s resource", m.resolved.Name, related.Labels().Slug)
	}
	bound := *inner
	bound.relation = m.binding(owner)

	return &bound, nil
}

func (m *relationManager) binding(owner any) *relationBinding {
	name := m.resolved.Name
	binding := &relationBinding{
		related: func() rows.Rows { return m.related(owner, name) },
		pickers: m.pickers,
	}
	switch m.resolved.Kind {
	case "has_one", "has_many":
		local := reflect.ValueOf(owner).Elem().FieldByIndex(m.localKey).Interface()
		foreign := m.resolved.ForeignKey
		binding.fill = func(record any) error {
			return setField(reflect.ValueOf(record).Elem().FieldByIndex(m.foreign), local)
		}
		binding.associate = func(ctx context.Context, record any) error {
			return m.of.Update(ctx, record, db.Values{foreign: local})
		}
		binding.dissociate = func(ctx context.Context, record any) error {
			return m.of.Update(ctx, record, db.Values{foreign: nil})
		}
	case "belongs_to_many":
		binding.created = func(ctx context.Context, key any) error {
			return m.owner.AttachTo(ctx, owner, name, key)
		}
		binding.attach = binding.created
		binding.detach = func(ctx context.Context, key any) error {
			return m.owner.DetachFrom(ctx, owner, name, key)
		}
	}

	return binding
}

type relationBinding struct {
	related func() rows.Rows
	// Runs before a create inserts the record, and created after it.
	fill                  func(record any) error
	created               func(ctx context.Context, key any) error
	attach, detach        func(ctx context.Context, key any) error
	associate, dissociate func(ctx context.Context, record any) error
	pickers               map[string]bind.Records
	// Its export's and import's routes and files name it.
	at origin
}

// RelationGroup is a tab of a record's page that holds several relation
// managers, one under the other.
type RelationGroup struct {
	name     string
	label    string
	icon     schema.Icon
	managers []RelationManagerItem
}

// NewRelationGroup returns a tab that says label, named for it in kebab case
// by the contract's naming rule, as "Writing work" is writing-work, holding
// managers.
func NewRelationGroup(label string, managers ...RelationManagerItem) *RelationGroup {
	return &RelationGroup{name: names.Kebab(label), label: label, managers: managers}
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
		if manager.ownerModel() != r.model.Type() {
			problems = append(problems, fmt.Errorf("a relation manager of %s's relation is among its managers, which are %s's", manager.ownerModel().Name(), r.model.Type().Name()))
			continue
		}
		if manager.user() != r.users.Type() {
			problems = append(problems, fmt.Errorf("a relation manager is for the users of type %s, but the resource's are %s", manager.user().Name(), r.users.Type().Name()))
			continue
		}
		if err := manager.resolve(); err != nil {
			problems = append(problems, fmt.Errorf("a relation manager: %w", err))
			continue
		}
		if names[manager.name()] {
			problems = append(problems, fmt.Errorf("the relation manager of %s is added twice: add it once", manager.name()))
		}
		names[manager.name()] = true
	}

	return problems
}

// A record that the owner is related to already is left out, unless the action allows duplicates.
func (r *resource) linkBase(ctx context.Context, action *bind.Action) rows.Rows {
	base := r.untrashed(r.scope(ctx))
	if !action.Picker.AllowDuplicates {
		base = base.WhereNotIn(r.keyColumn, r.relation.related().Select(r.keyColumn))
	}

	return base
}

func (r *resource) linkable(ctx context.Context, action *bind.Action, search string) ([]schema.SelectOption, error) {
	records := r.relation.pickers[action.Schema.Name]

	return records.Options(ctx, bind.OptionsQuery{Base: r.linkBase(ctx, action), Search: search})
}

func (r *resource) lockLinkable(ctx context.Context, action *bind.Action, key string) (any, error) {
	records := r.relation.pickers[action.Schema.Name]
	keys, err := records.Parse([]string{key})
	if err != nil {
		return nil, nil
	}
	base := r.linkBase(ctx, action)
	if records.Holds != nil {
		holds, err := records.Holds(ctx, base, keys)
		if err != nil || !holds {
			return nil, err
		}
	}
	record, err := r.linkBase(ctx, action).Where(r.keyColumn, "=", keys[0]).LockForUpdate().First(ctx)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}

	return record, nil
}

func (r *resource) linkRecord(ctx context.Context, builtin bind.Builtin, record any) error {
	switch builtin {
	case bind.BuiltinAttach:
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return err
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
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return err
		}
		return r.relation.detach(ctx, key)
	case bind.BuiltinDissociate:
		return r.relation.dissociate(ctx, record)
	}

	return fmt.Errorf("halogen: %s unlinks no record", builtin)
}
