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
//	halogen.NewRelationManager[models.User](func(u *models.User) *[]models.Post { return &u.Posts })
type RelationManager[O, R any, U auth.Authenticatable] struct {
	relation func(owner *O) any
	declared *Resource[R, U]
	title    string
	titleKey *i18n.Label
	icon     schema.Icon
	eager    bool
	badge    func(ctx context.Context, owner *O) (*schema.NavigationBadge, error)
	visible  func(owner *O) bool
	header   []action.Item
	// headerDeclared says that HeaderActions replaced the header's default.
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
	bound     map[*Resource[R, U]]*Resource[R, U]
}

// NewRelationManager returns the manager of relation, the owner's field of
// a has_many or belongs_to_many relationship, labelled with the
// relationship's name as a headline, such as "Reviewed Posts". Its header
// creates a record, and its rows edit and delete one, unless it sets its own
// actions.
func NewRelationManager[U auth.Authenticatable, O, R any](relation func(owner *O) *[]R) *RelationManager[O, R, U] {
	return newRelationManager[U, O, R](func(owner *O) any { return relation(owner) })
}

// NewHasOneRelationManager returns the manager of relation, the owner's
// field of a has_one relationship, as NewRelationManager does of a has_many
// one: its table holds the owner's one related record, which its foreign
// key relates.
func NewHasOneRelationManager[U auth.Authenticatable, O, R any](relation func(owner *O) **R) *RelationManager[O, R, U] {
	return newRelationManager[U, O, R](func(owner *O) any { return relation(owner) })
}

func newRelationManager[U auth.Authenticatable, O, R any](relation func(owner *O) any) *RelationManager[O, R, U] {
	return &RelationManager[O, R, U]{
		relation: relation,
		declared: NewResource[R, U]().ToolbarActions(),
		header:   []action.Item{createAction{}},
		bound:    map[*Resource[R, U]]*Resource[R, U]{},
	}
}

// createAction is a manager's default Create, which package action's
// NewCreateAction gives a host to restyle.
type createAction struct{}

func (createAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: bind.NewBuiltinAction(bind.BuiltinCreate, bind.ActionPage)}, nil
}

// Title sets the text of the manager's tab and heading: words, or a
// catalog's label, which reads in the request's locale.
func (m *RelationManager[O, R, U]) Title[T i18n.Words](title T) *RelationManager[O, R, U] {
	m.title, m.titleKey = i18n.WordsOf(title)

	return m
}

// Icon sets the icon before the text of the manager's tab.
func (m *RelationManager[O, R, U]) Icon(icon schema.Icon) *RelationManager[O, R, U] {
	m.icon = icon

	return m
}

// Eager sends the manager's table with the page, rather than when its tab
// shows it.
func (m *RelationManager[O, R, U]) Eager() *RelationManager[O, R, U] {
	m.eager = true

	return m
}

// BadgeFunc shows the badge that badge gives for the owner on the manager's
// tab, such as how many related records await something, or none for nil.
// The page loads the badges after it shows, so a badge that counts holds up
// no visit; badge reads the owner's records itself, outside the related
// resource's scope, so it narrows its own query as the scope would.
func (m *RelationManager[O, R, U]) BadgeFunc(badge func(ctx context.Context, owner *O) (*schema.NavigationBadge, error)) *RelationManager[O, R, U] {
	m.badge = badge

	return m
}

// VisibleFunc shows the manager only on the owners that visible accepts,
// such as the staff who write: a hidden manager's tab is absent, and its
// endpoints answer 404.
func (m *RelationManager[O, R, U]) VisibleFunc(visible func(owner *O) bool) *RelationManager[O, R, U] {
	m.visible = visible

	return m
}

// RecordTitleAttribute names the column that titles a related record, which
// Attach and Associate search and show their choices by.
func (m *RelationManager[O, R, U]) RecordTitleAttribute[V any](field func(p *R) *V) *RelationManager[O, R, U] {
	m.declared.RecordTitleAttribute(field)

	return m
}

// Form sets the form of the manager's create and edit modals, over a probe
// of R.
func (m *RelationManager[O, R, U]) Form[F FormSchema](build func(p *R) F) *RelationManager[O, R, U] {
	m.declared.Form(build)

	return m
}

// Table sets the manager's table, over a probe of R.
func (m *RelationManager[O, R, U]) Table[T TableSchema](build func(p *R) T) *RelationManager[O, R, U] {
	m.declared.Table(build)

	return m
}

// RulesFunc adds the rules that rules returns, for the user and the record,
// to the field of the manager's form that writes field's column, as a
// resource's RulesFunc does.
func (m *RelationManager[O, R, U]) RulesFunc[V any](field func(p *R) *V, rules func(ctx context.Context, record *R) ([]validation.Rule, error)) *RelationManager[O, R, U] {
	m.declared.RulesFunc(field, rules)

	return m
}

// FormLockedFunc locks the manager's edit modal on the related records that
// locked gives a reason for, as a resource's FormLockedFunc locks its edit
// page.
func (m *RelationManager[O, R, U]) FormLockedFunc(locked func(ctx context.Context, record *R) (string, error)) *RelationManager[O, R, U] {
	m.declared.FormLockedFunc(locked)

	return m
}

// MutateBeforeFill changes the values that the manager's edit modal starts
// from, as a resource's MutateBeforeFill does.
func (m *RelationManager[O, R, U]) MutateBeforeFill(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *RelationManager[O, R, U] {
	m.declared.MutateBeforeFill(hook)

	return m
}

// MutateBeforeCreate changes the values that the manager's create modal
// writes, as a resource's MutateBeforeCreate does.
func (m *RelationManager[O, R, U]) MutateBeforeCreate(hook func(ctx context.Context, data *form.FormData[R]) error) *RelationManager[O, R, U] {
	m.declared.MutateBeforeCreate(hook)

	return m
}

// MutateBeforeSave changes the values that the manager's edit modal writes,
// as a resource's MutateBeforeSave does.
func (m *RelationManager[O, R, U]) MutateBeforeSave(hook func(ctx context.Context, data *form.FormData[R], record *R) error) *RelationManager[O, R, U] {
	m.declared.MutateBeforeSave(hook)

	return m
}

// CreatedNotificationFunc sets the toast of a record that the manager's
// create modal created, or none for nil, in place of the panel's
// "Created".
func (m *RelationManager[O, R, U]) CreatedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *RelationManager[O, R, U] {
	m.declared.CreatedNotificationFunc(notification)

	return m
}

// SavedNotificationFunc sets the toast of a record that the manager's edit
// modal saved, or none for nil, in place of the panel's "Saved".
func (m *RelationManager[O, R, U]) SavedNotificationFunc(notification func(ctx context.Context, record *R) (*Notification, error)) *RelationManager[O, R, U] {
	m.declared.SavedNotificationFunc(notification)

	return m
}

// BeforeCreate sets the hook that runs before the manager creates a related
// record, as a resource's BeforeCreate does. The related resource's own
// hooks don't run on the manager's writes, so an invariant that both keep
// is the hook of each.
func (m *RelationManager[O, R, U]) BeforeCreate(hook func(ctx context.Context) error) *RelationManager[O, R, U] {
	m.declared.BeforeCreate(hook)

	return m
}

// AfterCreate sets the hook that runs once the manager created a related
// record, as a resource's AfterCreate does.
func (m *RelationManager[O, R, U]) AfterCreate(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	m.declared.AfterCreate(hook)

	return m
}

// BeforeSave sets the hook that runs before the manager saves a related
// record, as a resource's BeforeSave does.
func (m *RelationManager[O, R, U]) BeforeSave(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	m.declared.BeforeSave(hook)

	return m
}

// AfterSave sets the hook that runs once the manager saved a related
// record, as a resource's AfterSave does.
func (m *RelationManager[O, R, U]) AfterSave(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	m.declared.AfterSave(hook)

	return m
}

// BeforeDelete sets the hook that runs before the manager deletes a related
// record, as a resource's BeforeDelete does.
func (m *RelationManager[O, R, U]) BeforeDelete(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	m.declared.BeforeDelete(hook)

	return m
}

// AfterDelete sets the hook that runs once the manager deleted a related
// record, as a resource's AfterDelete does.
func (m *RelationManager[O, R, U]) AfterDelete(hook func(ctx context.Context, record *R) error) *RelationManager[O, R, U] {
	m.declared.AfterDelete(hook)

	return m
}

// HeaderActions sets the actions of the manager's header, by default
// action.NewCreateAction(): any of it, action.NewAttachAction() for a
// belongs_to_many relation and action.NewAssociateAction() for a has_many
// one.
func (m *RelationManager[O, R, U]) HeaderActions(items ...action.Item) *RelationManager[O, R, U] {
	m.header, m.headerDeclared = items, true

	return m
}

// Export sets the export of the owner's related records, which build
// returns over p, a probe of the related model, as a resource's Export does
// of its list: the default header shows it after Create, and it exports the
// records that the manager's table lists, under the related resource's
// policy. action.NewExportAction() places it in a header of the manager's
// own.
func (m *RelationManager[O, R, U]) Export[E ExportSchema](build func(p *R) E) *RelationManager[O, R, U] {
	m.declared.Export(build)

	return m
}

// Import sets the import of records related to the owner, which build
// returns over p, a probe of the related model, as a resource's Import
// does: each row writes through the manager's form, related to the owner,
// under the related resource's policy. The default header shows it after
// Create, and action.NewImportAction() places it in a header of the
// manager's own.
func (m *RelationManager[O, R, U]) Import[I ImportSchema](build func(p *R) I) *RelationManager[O, R, U] {
	m.declared.Import(build)

	return m
}

// RecordActions sets the actions of each row, by default a menu of the
// built-in Edit and Delete, which open the manager's form in a modal and
// delete the record: any record action, and action.NewDetachAction() or
// action.NewDissociateAction(), which unlink the record from the owner. An
// action that changes the record needs the related policy's Update beside
// its own Authorize.
func (m *RelationManager[O, R, U]) RecordActions(items ...action.Item) *RelationManager[O, R, U] {
	m.declared.RecordActions(items...)

	return m
}

// ToolbarActions sets the bulk actions of the manager's toolbar, by default
// none.
func (m *RelationManager[O, R, U]) ToolbarActions(items ...action.Item) *RelationManager[O, R, U] {
	m.declared.ToolbarActions(items...)

	return m
}

func (m *RelationManager[O, R, U]) registered() []registeredManager {
	return []registeredManager{{manager: m}}
}

func (m *RelationManager[O, R, U]) name() string {
	return m.resolved.Name
}

func (m *RelationManager[O, R, U]) ownerModel() reflect.Type {
	return reflect.TypeFor[O]()
}

func (m *RelationManager[O, R, U]) relatedModel() reflect.Type {
	return reflect.TypeFor[R]()
}

func (m *RelationManager[O, R, U]) user() reflect.Type {
	return reflect.TypeFor[U]()
}

func (m *RelationManager[O, R, U]) tab(ctx context.Context) schema.RelationManagerTab {
	label := m.title
	if m.titleKey != nil {
		label = m.titleKey.Message(ctx)
	}
	if label == "" {
		label = names.Headline(m.resolved.Name)
	}

	return schema.RelationManagerTab{Name: m.resolved.Name, Label: label, Icon: m.icon}
}

func (m *RelationManager[O, R, U]) isEager() bool {
	return m.eager
}

func (m *RelationManager[O, R, U]) hasBadge() bool {
	return m.badge != nil
}

func (m *RelationManager[O, R, U]) hasVisibility() bool {
	return m.visible != nil
}

func (m *RelationManager[O, R, U]) isVisibleFor(owner any) bool {
	return m.visible == nil || m.visible(owner.(*O))
}

func (m *RelationManager[O, R, U]) badgeFor(ctx context.Context, owner any) (*schema.NavigationBadge, error) {
	return m.badge(ctx, owner.(*O))
}

func (m *RelationManager[O, R, U]) headerActions() []bind.ActionItem {
	return m.headerSet
}

// resolve reads the manager's relation from the owner's model, and binds
// its header's actions, once.
func (m *RelationManager[O, R, U]) resolve() error {
	if m.booted {
		return m.bootErr
	}
	m.booted = true
	m.bootErr = errors.Join(m.resolveOnce()...)

	return m.bootErr
}

func (m *RelationManager[O, R, U]) resolveOnce() []error {
	probe, owner := bind.NewProbe[O]()
	relation, err := probe.Relation(m.relation(owner))
	if err != nil {
		return []error{err}
	}
	m.resolved = relation
	if !slices.Contains([]string{"has_one", "has_many", "belongs_to_many"}, relation.Kind) {
		return []error{fmt.Errorf("its %s relation is a %s: a relation manager takes a has_one, a has_many or a belongs_to_many", relation.Name, relation.Kind)}
	}
	var problems []error
	if relation.Kind != "belongs_to_many" {
		ownerFields, relatedFields := db.Fields(reflect.TypeFor[O]()), db.Fields(reflect.TypeFor[R]())
		local := slices.IndexFunc(ownerFields, func(f db.Field) bool { return f.Column == relation.LocalKey })
		foreign := slices.IndexFunc(relatedFields, func(f db.Field) bool { return f.Column == relation.ForeignKey })
		if local < 0 || foreign < 0 {
			return []error{fmt.Errorf("its %s relation's keys, %s of %s and %s of %s, aren't both columns: name them with the tag's local_key and foreign_key", relation.Name, relation.LocalKey, reflect.TypeFor[O]().Name(), relation.ForeignKey, reflect.TypeFor[R]().Name())}
		}
		m.localKey, m.foreign = ownerFields[local].Index, relatedFields[foreign].Index
		m.nullable = reflect.TypeFor[R]().FieldByIndex(m.foreign).Type.Kind() == reflect.Pointer
	}
	recordProbe, _ := bind.NewProbe[R]()
	target := bind.ActionTarget{Probe: recordProbe, Model: reflect.TypeFor[R](), User: reflect.TypeFor[U]()}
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
			if write, ok := action.Create.(func(context.Context, *R) (*R, error)); ok {
				m.declared.createRecord = write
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

// defaultTransfers returns the built-in Export and Import that the default
// header shows after Create, for the export and the import that the
// manager has.
func (m *RelationManager[O, R, U]) defaultTransfers() []action.Item {
	var items []action.Item
	if m.declared.exporter != nil {
		items = append(items, builtinItem(bind.BuiltinExport))
	}
	if m.declared.importer != nil {
		items = append(items, builtinItem(bind.BuiltinImport))
	}

	return items
}

// builtinItem is a header's built-in action that names nothing more.
type builtinItem bind.Builtin

func (b builtinItem) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: bind.NewBuiltinAction(bind.Builtin(b), bind.ActionPage)}, nil
}

// unbound returns the records' resource that the manager booted with
// related, before it is bound to an owner record, or nil.
func (m *RelationManager[O, R, U]) unbound(related anyResource) anyResource {
	resource, ok := related.(*Resource[R, U])
	if !ok {
		return nil
	}
	if inner, ok := m.bound[resource]; ok {
		return inner
	}

	return nil
}

// hasTransfers reports whether the manager exports or imports records.
func (m *RelationManager[O, R, U]) hasTransfers() bool {
	return m.declared.exporter != nil || m.declared.importer != nil
}

// transferDisks returns the disks that the manager's export and import
// name, each after what names it, once the manager is booted.
func (m *RelationManager[O, R, U]) transferDisks() [][2]string {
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

// rowActions returns the actions of the manager's rows and toolbar, bound
// over R, for the checks that depend on the relation.
func (m *RelationManager[O, R, U]) rowActions() []*bind.Action {
	probe, _ := bind.NewProbe[R]()
	target := bind.ActionTarget{Probe: probe, Model: reflect.TypeFor[R](), User: reflect.TypeFor[U]()}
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

// linkProblem refuses a built-in that the relation's kind can't run:
// attaching and detaching need a belongs_to_many, associating and
// dissociating a has_one or a has_many, and dissociating a foreign key that
// holds NULL.
func (m *RelationManager[O, R, U]) linkProblem(builtin bind.Builtin) error {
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
			return fmt.Errorf("it can't dissociate a record: its foreign key %s holds no NULL. Make %s's field a pointer, or remove action.NewDissociateAction and action.NewDissociateBulkAction", m.resolved.ForeignKey, reflect.TypeFor[R]().Name())
		}
	}

	return nil
}

// picker returns the records that an Attach's or an Associate's modal
// picks from, titled by the manager's record title attribute.
func (m *RelationManager[O, R, U]) picker(picked *bind.Picker) (bind.Records, error) {
	if m.declared.title == nil {
		return bind.Records{}, fmt.Errorf("it picks records by their title: name the column with the manager's RecordTitleAttribute")
	}
	probe, p := bind.NewProbe[R]()
	field, err := m.declared.title(probe, p)
	if err != nil {
		return bind.Records{}, fmt.Errorf("its record title attribute: %w", err)
	}
	title := field.Column
	choices := bind.Choices[R]{Title: title, Search: picked.SearchColumns}
	if picked.Narrow != nil {
		if picked.Related != reflect.TypeFor[R]() {
			return bind.Records{}, fmt.Errorf("its QueryFunc narrows a query of %s, but the manager's records are %s", picked.Related, reflect.TypeFor[R]())
		}
		if picked.User != reflect.TypeFor[U]() {
			return bind.Records{}, fmt.Errorf("its QueryFunc narrows the records for a *%s, but the panel's users are %s", picked.User.Name(), reflect.TypeFor[U]().Name())
		}
		choices.Narrow = func(ctx context.Context, query *model.Builder[R]) *model.Builder[R] {
			return picked.Narrow(ctx, query).(*model.Builder[R])
		}
	}

	return bind.NewRecords(choices)
}

// boot binds the manager to related, the panel's resource of R, whose
// policy and scope bound the manager's records: a resource of R that the
// manager copies them from, with the manager's own form, table and actions.
func (m *RelationManager[O, R, U]) boot(related anyResource) error {
	if err := m.resolve(); err != nil {
		return err
	}
	resource, ok := related.(*Resource[R, U])
	if !ok {
		return fmt.Errorf("its related records' resource, %s, isn't a halogen.Resource[%s, %s], whose policy and scope the manager keeps to", related.Labels().Slug, reflect.TypeFor[R]().Name(), reflect.TypeFor[U]().Name())
	}
	if _, ok := m.bound[resource]; ok {
		return nil
	}
	labels := resource.labels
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
	inner.labels, inner.activitySource = resource.labels, resource
	inner.policy, inner.trash = resource.policy, resource.trash
	inner.query, inner.parentKeys = resource.query, resource.parentKeys
	inner.owner, inner.shared = resource.owner, resource.shared
	inner.version, inner.withoutVersionCheck = resource.version, resource.withoutVersionCheck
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
	m.bound[resource] = &inner

	return nil
}

// bind returns the resource of the owner's related records, within
// related's scope, which the manager booted with.
func (m *RelationManager[O, R, U]) bind(related anyResource, owner any) (anyResource, error) {
	inner, ok := m.bound[related.(*Resource[R, U])]
	if !ok {
		return nil, fmt.Errorf("halogen: the %s relation manager isn't booted with the %s resource", m.resolved.Name, related.Labels().Slug)
	}
	bound := *inner
	bound.relation = m.binding(owner.(*O))

	return &bound, nil
}

// binding returns how the manager's resource reaches owner's related
// records, and links and unlinks them.
func (m *RelationManager[O, R, U]) binding(owner *O) *relationBinding[R] {
	name := m.resolved.Name
	binding := &relationBinding[R]{
		related: func() *model.Builder[R] { return model.Related[R](owner, name) },
		pickers: m.pickers,
	}
	switch m.resolved.Kind {
	case "has_one", "has_many":
		local := reflect.ValueOf(owner).Elem().FieldByIndex(m.localKey).Interface()
		foreign := m.resolved.ForeignKey
		binding.fill = func(record *R) error {
			return setField(reflect.ValueOf(record).Elem().FieldByIndex(m.foreign), local)
		}
		binding.associate = func(ctx context.Context, record *R) error {
			return model.Update(ctx, record, db.Values{foreign: local})
		}
		binding.dissociate = func(ctx context.Context, record *R) error {
			return model.Update(ctx, record, db.Values{foreign: nil})
		}
	case "belongs_to_many":
		binding.created = func(ctx context.Context, key any) error {
			return model.Attach(ctx, owner, name, key)
		}
		binding.attach = binding.created
		binding.detach = func(ctx context.Context, key any) error {
			_, err := model.Detach(ctx, owner, name, key)
			return err
		}
	}

	return binding
}

// relationBinding is how a relation manager's resource reaches its owner's
// related records: its reads keep to them, a create relates the record to
// the owner, and the manager's built-ins link and unlink records.
type relationBinding[M any] struct {
	// related returns the owner's related records.
	related func() *model.Builder[M]
	// fill sets the owner's key on a record before a create inserts it.
	fill func(record *M) error
	// created relates a record, by its key, to the owner once a create has
	// inserted it.
	created               func(ctx context.Context, key any) error
	attach, detach        func(ctx context.Context, key any) error
	associate, dissociate func(ctx context.Context, record *M) error
	// pickers are the records that each linking header action picks from.
	pickers map[string]bind.Records
	// at is where the manager sits, which its export's and import's routes
	// and files name: its owner's resource, the owner record's route key
	// and the relation.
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

// registeredManager is a manager of a resource's record pages, with the
// group whose tab holds it.
type registeredManager struct {
	manager relationManaging
	group   *RelationGroup
}

// relationManaging is a relation manager, whatever its models.
type relationManaging interface {
	RelationManagerItem
	name() string
	ownerModel() reflect.Type
	relatedModel() reflect.Type
	user() reflect.Type
	tab(ctx context.Context) schema.RelationManagerTab
	isEager() bool
	hasBadge() bool
	hasVisibility() bool
	isVisibleFor(owner any) bool
	badgeFor(ctx context.Context, owner any) (*schema.NavigationBadge, error)
	headerActions() []bind.ActionItem
	resolve() error
	boot(related anyResource) error
	unbound(related anyResource) anyResource
	bind(related anyResource, owner any) (anyResource, error)
	hasTransfers() bool
	transferDisks() [][2]string
	importsRecords() bool
}

// RelationManagers sets the relation managers under the resource's edit and
// View pages: one shows as a section, and several as tabs, which the URL's
// relation, such as ?relation=posts, opens. A *RelationGroup puts several in
// one tab.
func (r *Resource[M, U]) RelationManagers(items ...RelationManagerItem) *Resource[M, U] {
	r.managers = nil
	for _, item := range items {
		r.managers = append(r.managers, item.registered()...)
	}

	return r
}

// CombineRelationManagersWithFormTabs shows the record's form as the first
// of the managers' tabs, in one row.
func (r *Resource[M, U]) CombineRelationManagersWithFormTabs() *Resource[M, U] {
	r.combineManagers = true

	return r
}

// relationManagers returns the resource's relation managers, as it
// registers them.
func (r *Resource[M, U]) relationManagers() []registeredManager {
	return r.withRelationPages(r.managers)
}

// isCombinedWithFormTabs reports whether the record's form is the first of
// the managers' tabs.
func (r *Resource[M, U]) isCombinedWithFormTabs() bool {
	return r.combineManagers
}

// managerProblems resolves the resource's relation managers, each over its
// owner's model, M.
func (r *Resource[M, U]) managerProblems() []error {
	var problems []error
	names := map[string]bool{}
	for _, entry := range r.relationManagers() {
		manager := entry.manager
		if manager.ownerModel() != reflect.TypeFor[M]() {
			problems = append(problems, fmt.Errorf("a relation manager of %s's relation is among its managers, which are %s's", manager.ownerModel().Name(), reflect.TypeFor[M]().Name()))
			continue
		}
		if manager.user() != reflect.TypeFor[U]() {
			problems = append(problems, fmt.Errorf("a relation manager is for the users of type %s, but the resource's are %s", manager.user().Name(), reflect.TypeFor[U]().Name()))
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

// linkBase returns the records that action may link to the resource's
// owner: those of the related resource's scope that the owner isn't related
// to yet, unless the action allows duplicates.
func (r *Resource[M, U]) linkBase(ctx context.Context, action *bind.Action) *model.Builder[M] {
	base := r.untrashed(r.scope(ctx))
	if !action.Picker.AllowDuplicates {
		base = base.WhereNotIn(r.keyColumn, r.relation.related().Select(r.keyColumn))
	}

	return base
}

func (r *Resource[M, U]) linkable(ctx context.Context, action *bind.Action, search string) ([]schema.SelectOption, error) {
	records := r.relation.pickers[action.Schema.Name]

	return records.Options(ctx, bind.OptionsQuery{Base: r.linkBase(ctx, action), Search: search})
}

// lockLinkable returns the record whose key is key, read and locked in
// ctx's transaction, when action may link it, or nil.
func (r *Resource[M, U]) lockLinkable(ctx context.Context, action *bind.Action, key string) (any, error) {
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

	return &record, nil
}

// linkRecord links record to the resource's owner, as the built-in Attach
// or Associate does.
func (r *Resource[M, U]) linkRecord(ctx context.Context, builtin bind.Builtin, record any) error {
	switch builtin {
	case bind.BuiltinAttach:
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return err
		}
		return r.relation.attach(ctx, key)
	case bind.BuiltinAssociate:
		return r.relation.associate(ctx, record.(*M))
	}

	return fmt.Errorf("halogen: %s links no record", builtin)
}

// unlink unlinks record from the resource's owner, as the built-in Detach
// or Dissociate does. The record itself stays.
func (r *Resource[M, U]) unlink(ctx context.Context, builtin bind.Builtin, record any) error {
	switch builtin {
	case bind.BuiltinDetach:
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return err
		}
		return r.relation.detach(ctx, key)
	case bind.BuiltinDissociate:
		return r.relation.dissociate(ctx, record.(*M))
	}

	return fmt.Errorf("halogen: %s unlinks no record", builtin)
}
