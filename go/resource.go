package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// FormSchema is a resource's form, such as a *form.Form, which the resource
// resolves over its model when the panel registers.
type FormSchema interface {
	BindForm(probe *bind.Probe) (bind.Form, error)
}

// TableSchema is a resource's table, such as a *table.Table, which the
// resource resolves over its model when the panel registers.
type TableSchema interface {
	BindTable(probe *bind.Probe, title string) (bind.Table, error)
}

// Policy is what the users of type U may do with the records of a model M:
// an ability for each of a resource's operations, as the application's
// policies write them. A resource refuses to boot with a policy that leaves
// out ViewAny, Create, Update or Delete, so that no operation is open by
// omission; one that its users may all do takes an ability that returns
// nil. View may be left out: the users view the records they may update.
type Policy[M any, U auth.Authenticatable] struct {
	ViewAny func() auth.Ability[U]
	Create  func() auth.Ability[U]
	View    func(record *M) auth.Ability[U]
	Update  func(record *M) auth.Ability[U]
	Delete  func(record *M) auth.Ability[U]
}

// Resource is a model's pages in a panel: its list, its View page, and its
// create and edit pages, for the users of type U. Its slug and labels derive
// from the model's name by the contract's naming rule, "products" and
// "product" for Product, unless it sets its own.
//
// Go infers neither type parameter from the resource's setters, so a
// resource names both:
//
//	halogen.NewResource[models.Product, models.User]()
type Resource[M any, U auth.Authenticatable] struct {
	labels              Labels
	policy              Policy[M, U]
	form                func(probe *bind.Probe, p *M) (bind.Form, error)
	table               func(probe *bind.Probe, p *M, title string) (bind.Table, error)
	query               func(query *model.Builder[M], user *U) *model.Builder[M]
	owner               func(probe *bind.Probe, p *M) (bind.Field, error)
	shared              bool
	simple              bool
	version             func(probe *bind.Probe, p *M) (bind.Field, error)
	withoutVersionCheck bool
	withoutTransactions bool
	title               func(probe *bind.Probe, p *M) (bind.Field, error)
	rules               []columnRules[M]
	formLocked          func(ctx context.Context, record *M) (string, error)
	mutateBeforeFill    func(ctx context.Context, data *FormData[M], record *M) error
	mutateBeforeCreate  func(ctx context.Context, data *FormData[M]) error
	mutateBeforeSave    func(ctx context.Context, data *FormData[M], record *M) error
	beforeCreate        func(ctx context.Context) error
	afterCreate         func(ctx context.Context, record *M) error
	beforeSave          func(ctx context.Context, record *M) error
	afterSave           func(ctx context.Context, record *M) error
	beforeDelete        func(ctx context.Context, record *M) error
	afterDelete         func(ctx context.Context, record *M) error

	// What Boot resolves, once.
	booted       bool
	bootErr      error
	keyColumn    string
	routeKey     string
	declared     schema.Resource
	inputs       []bind.Input
	adjustments  []bind.Adjustment
	disabledWhen *schema.Expr
	sortable     []string
	searchable   []string
	pageSizes    []int
	filters      []bind.Filter
	tabs         []bind.Tab
	cursor       bool
	counts       map[string]string
	indexColumns []string
	titleColumn  string
	columnRules  map[string][]func(ctx context.Context, record *M) ([]validation.Rule, error)
	ownerField   *bind.Field
	versionField *bind.Field
	updatedAt    *bind.Field
}

// columnRules are the rules that a resource's RulesFunc adds to the field of
// a column.
type columnRules[M any] struct {
	field func(probe *bind.Probe, p *M) (bind.Field, error)
	rules func(ctx context.Context, record *M) ([]validation.Rule, error)
}

// NewResource returns the resource of the model M for the users of type U.
func NewResource[M any, U auth.Authenticatable]() *Resource[M, U] {
	return &Resource[M, U]{labels: NewLabels(reflect.TypeFor[M]().Name())}
}

// Slug sets the segment of the resource's URLs, in kebab case, such as
// catalog-products.
func (r *Resource[M, U]) Slug(slug string) *Resource[M, U] {
	r.labels.Slug = slug

	return r
}

// ModelLabel sets the name of one record, such as "product".
func (r *Resource[M, U]) ModelLabel(label string) *Resource[M, U] {
	r.labels.ModelLabel = label

	return r
}

// PluralModelLabel sets the name of several records, such as "products".
func (r *Resource[M, U]) PluralModelLabel(label string) *Resource[M, U] {
	r.labels.PluralModelLabel = label

	return r
}

// NavigationLabel sets the label of the resource's item in the panel's
// navigation, such as "Products".
func (r *Resource[M, U]) NavigationLabel(label string) *Resource[M, U] {
	r.labels.NavigationLabel = label

	return r
}

// Policy sets what the panel's users may do with the resource's records.
func (r *Resource[M, U]) Policy(policy Policy[M, U]) *Resource[M, U] {
	r.policy = policy

	return r
}

// QueryFunc sets the resource's scope: the query that every read and write
// of its records keeps to, which narrow returns from the resource's query
// for user, such as the posts that a writer wrote:
//
//	resource.QueryFunc(func(query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
//		return query.Where("author_id", "=", user.ID)
//	})
//
// A record outside the scope is a 404, as if it didn't exist.
func (r *Resource[M, U]) QueryFunc(narrow func(query *model.Builder[M], user *U) *model.Builder[M]) *Resource[M, U] {
	r.query = narrow

	return r
}

// Simple makes the resource create and edit its records in its list's
// modal, as Filament's simple resources do, with no create or edit page:
// a write goes back to the list.
func (r *Resource[M, U]) Simple() *Resource[M, U] {
	r.simple = true

	return r
}

// TenantOwnershipRelationship names the column that holds the tenant of
// each record, in a panel with tenants, by a pointer into p, a probe of the
// model, such as func(p *models.Post) *int64 { return &p.PublicationID }:
// the resource lists and finds the records of the request's tenant alone,
// and a record that it creates belongs to that tenant.
func (r *Resource[M, U]) TenantOwnershipRelationship[K any](field func(p *M) *K) *Resource[M, U] {
	r.owner = func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) }

	return r
}

// WithoutTenantScope shares the resource's records across the tenants of a
// panel with tenants, such as the staff who work for every title.
func (r *Resource[M, U]) WithoutTenantScope() *Resource[M, U] {
	r.shared = true

	return r
}

// Version names the integer column that holds each record's version, which
// every save increments, by a pointer into p, a probe of the model. A save
// that carries an older version than the record's writes nothing, and the
// form merges the other save's values. Without it, a record's version is its
// updated_at, when the model has one, or else a hash of the edit page's
// fields, which misses a change to a column that the form doesn't show.
func (r *Resource[M, U]) Version[V ~int | ~int32 | ~int64](field func(p *M) *V) *Resource[M, U] {
	r.version = func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) }

	return r
}

// WithoutVersionCheck lets a save write over a record whatever version it
// carries.
func (r *Resource[M, U]) WithoutVersionCheck() *Resource[M, U] {
	r.withoutVersionCheck = true

	return r
}

// WithoutDatabaseTransactions runs the resource's creates, saves and
// deletes outside the transaction that the panel's DatabaseTransactions
// wraps them in, such as a create whose AfterCreate sends mail that mustn't
// wait for a commit. A write that needs a transaction of its own still runs
// in one: a save that sends its record's version, a create or a save that
// links records through a belongs-to-many field, and a save of a form that
// FormLockedFunc locks or whose tree select leaves the record out.
func (r *Resource[M, U]) WithoutDatabaseTransactions() *Resource[M, U] {
	r.withoutTransactions = true

	return r
}

// databaseTransactions reports whether the resource's writes run in a
// transaction of their own, given panel, whether the panel's do.
func (r *Resource[M, U]) databaseTransactions(panel bool) bool {
	return panel && !r.withoutTransactions
}

// RecordTitleAttribute names the column that names each record in titles
// and messages, such as a post's headline on its edit page, by a pointer
// into p, a probe of the model, such as
// func(p *models.Post) *string { return &p.Title }. The list and the record
// pages send the column with each record, and a record's card shows it as
// its title.
func (r *Resource[M, U]) RecordTitleAttribute[V any](field func(p *M) *V) *Resource[M, U] {
	r.title = func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) }

	return r
}

// RulesFunc adds the rules that rules returns, for the user on ctx and the
// record being saved, nil on a create, to those of the form's field of the
// column that field points to in p, a probe of the model, such as a post's
// author, whom a writer may only set to themselves:
//
//	resource.RulesFunc(func(p *models.Post) *int64 { return &p.UserID },
//		func(ctx context.Context, _ *models.Post) ([]validation.Rule, error) {
//			return []validation.Rule{rule.In(auth.User[models.User](ctx).ID)}, nil
//		})
//
// The resource refuses to boot on rules of a column that no field of its
// form writes, since nothing would ever check them.
func (r *Resource[M, U]) RulesFunc[V any](field func(p *M) *V, rules func(ctx context.Context, record *M) ([]validation.Rule, error)) *Resource[M, U] {
	r.rules = append(r.rules, columnRules[M]{
		field: func(probe *bind.Probe, p *M) (bind.Field, error) { return probe.Resolve(field(p)) },
		rules: rules,
	})

	return r
}

// FormLockedFunc sets why a record's form is locked for the user on ctx,
// which locked returns, or "" when it isn't, such as an issue that went
// out: its edit page shows the form read-only under the reason, and a save
// fails with a 409 and the reason before it validates anything. The save
// reads the record again with its row locked, inside its transaction, and
// asks again, so that a change that came between the two, such as a send
// that races the save, locks it too.
func (r *Resource[M, U]) FormLockedFunc(locked func(ctx context.Context, record *M) (string, error)) *Resource[M, U] {
	r.formLocked = locked

	return r
}

// FormLocked returns why record's form is locked for the user on ctx, by
// FormLockedFunc, or "" when it isn't.
func (r *Resource[M, U]) FormLocked(ctx context.Context, record any) (string, error) {
	if r.formLocked == nil {
		return "", nil
	}

	return r.formLocked(ctx, record.(*M))
}

// MutateBeforeFill sets the hook that changes the values that the edit and
// View pages start record's form with, through data, a copy of the record,
// such as a value that the page shows in another unit than the column
// stores. The record's version stays the stored record's, and a field that
// the user may not see stays out of the page.
func (r *Resource[M, U]) MutateBeforeFill(hook func(ctx context.Context, data *FormData[M], record *M) error) *Resource[M, U] {
	r.mutateBeforeFill = hook

	return r
}

// MutateBeforeCreate sets the hook that changes the values that a create
// writes, through data, once the form is valid and before BeforeCreate. An
// error halts the create.
func (r *Resource[M, U]) MutateBeforeCreate(hook func(ctx context.Context, data *FormData[M]) error) *Resource[M, U] {
	r.mutateBeforeCreate = hook

	return r
}

// MutateBeforeSave sets the hook that changes the values that a save writes
// to record, through data, once the form is valid and before BeforeSave. An
// error halts the save.
func (r *Resource[M, U]) MutateBeforeSave(hook func(ctx context.Context, data *FormData[M], record *M) error) *Resource[M, U] {
	r.mutateBeforeSave = hook

	return r
}

// BeforeCreate sets the hook that runs before the resource creates a
// record, once its form is valid. An error halts the create.
func (r *Resource[M, U]) BeforeCreate(hook func(ctx context.Context) error) *Resource[M, U] {
	r.beforeCreate = hook

	return r
}

// AfterCreate sets the hook that runs once the resource created record. An
// error halts the request, and rolls the create back in a panel with
// database transactions, or when the form links records through a
// belongs-to-many field.
func (r *Resource[M, U]) AfterCreate(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.afterCreate = hook

	return r
}

// BeforeSave sets the hook that runs before the resource saves record, once
// its form is valid, with the record as it is stored. An error halts the
// save.
func (r *Resource[M, U]) BeforeSave(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.beforeSave = hook

	return r
}

// AfterSave sets the hook that runs once the resource saved record. An
// error halts the request, and rolls the save back in a panel with database
// transactions, or when the save sends the record's version or the form
// links records through a belongs-to-many field.
func (r *Resource[M, U]) AfterSave(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.afterSave = hook

	return r
}

// BeforeDelete sets the hook that runs before the resource deletes record.
// An error halts the delete.
func (r *Resource[M, U]) BeforeDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.beforeDelete = hook

	return r
}

// AfterDelete sets the hook that runs once the resource deleted record, with
// the record as it was. An error halts the request, and rolls the delete
// back in a panel with database transactions.
func (r *Resource[M, U]) AfterDelete(hook func(ctx context.Context, record *M) error) *Resource[M, U] {
	r.afterDelete = hook

	return r
}

// Form sets the resource's create and edit form, which build returns over p,
// a probe of the model whose fields its fields point to:
//
//	resource.Form(func(p *models.Product) *form.Form {
//		return form.New(form.NewTextInput(&p.Name).Required())
//	})
func (r *Resource[M, U]) Form[F FormSchema](build func(p *M) F) *Resource[M, U] {
	r.form = func(probe *bind.Probe, p *M) (bind.Form, error) { return build(p).BindForm(probe) }

	return r
}

// Table sets the resource's list, which build returns over p, a probe of the
// model whose fields its columns point to:
//
//	resource.Table(func(p *models.Product) *table.Table {
//		return table.New(table.NewTextColumn(&p.Name).Searchable().Sortable())
//	})
func (r *Resource[M, U]) Table[T TableSchema](build func(p *M) T) *Resource[M, U] {
	r.table = func(probe *bind.Probe, p *M, title string) (bind.Table, error) {
		return build(p).BindTable(probe, title)
	}

	return r
}

// Boot resolves the resource's form and table over its model, once.
func (r *Resource[M, U]) Boot() error {
	if r.booted {
		return r.bootErr
	}
	r.booted = true
	r.bootErr = errors.Join(r.boot()...)

	return r.bootErr
}

func (r *Resource[M, U]) boot() []error {
	modelType := reflect.TypeFor[M]()
	key, err := keyColumn(modelType)
	if err != nil {
		return []error{err}
	}
	r.keyColumn, r.routeKey = key, key
	if named, ok := any(new(M)).(interface{ RouteKeyName() string }); ok {
		r.routeKey = named.RouteKeyName()
	}

	problems := r.policyProblems()
	probe, p := bind.NewProbe[M]()
	if r.title != nil {
		field, err := r.title(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its record title attribute: %w", err))
		} else {
			r.titleColumn = field.Column
		}
	}
	var form bind.Form
	if r.form != nil {
		if form, err = r.form(probe, p); err != nil {
			problems = append(problems, fmt.Errorf("its form: %w", err))
		}
	}
	var table bind.Table
	if r.table == nil {
		problems = append(problems, fmt.Errorf("it has no table: give it one with Table"))
	} else if table, err = r.table(probe, p, r.titleColumn); err != nil {
		problems = append(problems, fmt.Errorf("its table: %w", err))
	}
	r.columnRules = map[string][]func(ctx context.Context, record *M) ([]validation.Rule, error){}
	for _, extra := range r.rules {
		field, err := extra.field(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its RulesFunc: %w", err))
			continue
		}
		if !slices.ContainsFunc(form.Inputs, func(input bind.Input) bool { return input.Field.Column == field.Column }) {
			problems = append(problems, fmt.Errorf("its RulesFunc checks the %s column, which no field of its form writes: add a field of the column to the form, or remove the rules", field.Column))
			continue
		}
		r.columnRules[field.Column] = append(r.columnRules[field.Column], extra.rules)
	}
	if !IsKebab(r.labels.Slug) {
		problems = append(problems, fmt.Errorf("its slug %q isn't in kebab case: set one with Slug, such as %q", r.labels.Slug, Kebab(r.labels.Slug)))
	}
	if r.owner != nil && r.shared {
		problems = append(problems, fmt.Errorf("it both names its tenant's column and shares its records across tenants: keep TenantOwnershipRelationship or WithoutTenantScope"))
	}
	if r.owner != nil {
		field, err := r.owner(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its tenant's column: %w", err))
		} else {
			r.ownerField = &field
		}
	}
	if r.version != nil {
		field, err := r.version(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its version's column: %w", err))
		} else {
			r.versionField = &field
		}
	}
	for _, field := range db.Fields(modelType) {
		if field.Column == "updated_at" {
			r.updatedAt = &bind.Field{Column: field.Column, Index: field.Index}
		}
	}
	for _, input := range form.Inputs {
		if input.Field.Column == "version" && !r.withoutVersionCheck {
			problems = append(problems, fmt.Errorf("its form has a field named version, the key that a save's version takes: rename its column, or opt out with WithoutVersionCheck"))
		}
		if _, ok := input.UniqueWhere.(func(*model.Builder[M]) *model.Builder[M]); input.UniqueWhere != nil && !ok {
			problems = append(problems, fmt.Errorf("its %s field's UniqueWhere narrows a query of another model than %s: write it over *model.Builder[%s]", input.Field.Column, modelType.Name(), modelType.Name()))
		}
	}

	r.inputs, r.sortable, r.searchable, r.pageSizes = form.Inputs, table.Sortable, table.Searchable, table.PageSizes
	r.adjustments, r.disabledWhen = form.Adjustments, form.DisabledWhen
	r.filters, r.tabs, r.cursor, r.counts = table.Filters, table.Tabs, table.Cursor, table.Counts
	// The default sort's columns are the table's to sort by, as its sortable
	// columns are.
	defaultSort := table.Schema.DefaultSortThen
	if table.Schema.DefaultSort != nil {
		defaultSort = append([]schema.DefaultSort{*table.Schema.DefaultSort}, defaultSort...)
	}
	for _, level := range defaultSort {
		if !slices.Contains(r.sortable, level.Column) {
			r.sortable = append(r.sortable, level.Column)
		}
	}
	r.declared = schema.Resource{
		Slug:               r.labels.Slug,
		ModelLabel:         r.labels.ModelLabel,
		PluralModelLabel:   r.labels.PluralModelLabel,
		NavigationLabel:    r.labels.NavigationLabel,
		RecordRouteKeyName: r.routeKey,
		Form:               form.Schema,
		Table:              table.Schema,
	}
	if r.titleColumn != "" {
		r.declared.RecordTitleAttribute = new(r.titleColumn)
	}
	r.indexColumns = indexColumns(r.routeKey, r.titleColumn, table.Schema)

	return problems
}

// policyProblems refuses a policy that leaves out an ability that the
// resource's pages need, which would let everyone whom the panel lets in do
// it.
func (r *Resource[M, U]) policyProblems() []error {
	var missing []string
	for _, ability := range []struct {
		name string
		set  bool
	}{
		{"ViewAny", r.policy.ViewAny != nil},
		{"Create", r.policy.Create != nil},
		{"Update", r.policy.Update != nil},
		{"Delete", r.policy.Delete != nil},
	} {
		if !ability.set {
			missing = append(missing, ability.name)
		}
	}
	if len(missing) == 0 {
		return nil
	}
	names := strings.Join(missing, ", ")
	if last := len(missing) - 1; last > 0 {
		names = strings.Join(missing[:last], ", ") + " and " + missing[last]
	}

	return []error{fmt.Errorf("its policy leaves out %s: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in", names)}
}

// indexColumns returns the attributes that the list sends of each record:
// its route key, its title attribute, and the table's columns with the
// columns of their descriptions.
func indexColumns(routeKey, title string, table schema.Table) []string {
	columns := []string{routeKey}
	if title != "" && title != routeKey {
		columns = append(columns, title)
	}
	for _, column := range table.Columns {
		for _, prop := range []string{"name", "description"} {
			var name string
			if value, ok := column.Props[prop]; ok && json.Unmarshal(value, &name) == nil && !slices.Contains(columns, name) {
				columns = append(columns, name)
			}
		}
	}

	return columns
}

// keyColumn returns the column of the model's ID.
func keyColumn(t reflect.Type) (string, error) {
	key, err := model.KeyField(t)
	if err != nil {
		return "", err
	}
	for _, field := range db.Fields(t) {
		if slices.Equal(field.Index, key.Index) {
			return field.Column, nil
		}
	}

	return "", fmt.Errorf("%s's ID is no column", t.Name())
}

// Labels returns the resource's slug and labels.
func (r *Resource[M, U]) Labels() Labels {
	return r.labels
}

// RouteKeyName returns the column whose value is a record's segment in the
// resource's URLs: the model's RouteKeyName, or its ID's column.
func (r *Resource[M, U]) RouteKeyName() string {
	return r.routeKey
}

// RouteKey returns the record's segment in the resource's URLs.
func (r *Resource[M, U]) RouteKey(record any) (string, error) {
	key, err := model.RouteKey(record, r.routeKey)
	if err != nil {
		return "", err
	}

	return fmt.Sprint(key), nil
}

// IsSimple reports whether the resource creates and edits its records in
// its list's modal.
func (r *Resource[M, U]) IsSimple() bool {
	return r.simple
}

// HasTenantOwnership reports whether the resource names its tenant's column
// or shares its records across tenants.
func (r *Resource[M, U]) HasTenantOwnership() bool {
	return r.owner != nil || r.shared
}

// NavigationItem returns the resource's item in the navigation of the panel
// whose resources are under base, such as /admin.
func (r *Resource[M, U]) NavigationItem(base string) schema.NavigationItem {
	url := base + "/" + r.labels.Slug

	return schema.NavigationItem{Label: r.labels.NavigationLabel, URL: url, ActivePattern: url + "*"}
}

// Declared returns the resource's schema as the user on ctx sees it:
// without the fields and the layouts that their VisibleFor hides, with the
// fields that their EditableFor locks read-only, and with the texts and the
// settings that the request gives the form, such as its labels in the
// request's locale.
func (r *Resource[M, U]) Declared(ctx context.Context) (schema.Resource, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return schema.Resource{}, err
	}
	declared := r.declared
	declared.Form, err = r.formFor(ctx, access)

	return declared, err
}

// formFor returns the resource's form for the request on ctx, as access,
// the user's, shows its fields.
func (r *Resource[M, U]) formFor(ctx context.Context, access bind.Access) (schema.Form, error) {
	form, err := bind.Adjust(ctx, r.adjustments, r.declared.Form)
	if err != nil {
		return schema.Form{}, err
	}

	return bind.Defaults(ctx, r.inputs, access.Form(form))
}

// lockedForm returns the form of record's edit page for the user on ctx
// while the form's DisabledWhen holds over the record, with every field
// read-only and no save, or nil when it doesn't lock the record.
func (r *Resource[M, U]) lockedForm(ctx context.Context, record any) (*schema.Form, error) {
	stored, err := wireRecord(record)
	if err != nil {
		return nil, err
	}
	locked, err := r.isDisabledFor(stored)
	if err != nil || !locked {
		return nil, err
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	form, err := r.formFor(ctx, access.LockAll(r.inputs))
	form.Locked = new(true)

	return &form, err
}

// isDisabledFor reports whether the form's DisabledWhen holds over stored,
// the record that the edit page opens, as the browser reads its values.
func (r *Resource[M, U]) isDisabledFor(stored schema.ResourceRecord) (bool, error) {
	if r.disabledWhen == nil {
		return false, nil
	}
	values := make(map[string]any, len(stored))
	for column, value := range stored {
		var decoded any
		if err := json.Unmarshal(value, &decoded); err != nil {
			return false, err
		}
		values[column] = decoded
	}

	return r.disabledWhen.Evaluate(values), nil
}

// fieldAccess returns what the user on ctx may do with the form's fields.
func (r *Resource[M, U]) fieldAccess(ctx context.Context) (bind.Access, error) {
	return bind.ResolveAccess(ctx, r.inputs)
}

// scoped returns the query of the records that the user may reach in ctx's
// request: the records of its tenant, within the resource's scope.
func (r *Resource[M, U]) scoped(ctx context.Context) *model.Builder[M] {
	builder := model.Query[M]()
	if tenant, ok := tenantOf(ctx); ok && r.ownerField != nil {
		builder = builder.Where(r.ownerField.Column, "=", tenant.key)
	}
	if r.query != nil {
		builder = r.query(builder, auth.User[U](ctx))
	}

	return builder
}

// Query returns the list's query that req's query string asks for: search,
// which the table's searchable columns take; sort, a comma-separated list of
// its sortable columns, each -column from the highest value down, or else
// the table's default sort; filter[name], its filters' values, or else their
// defaults while the query string sets none of them, and filter[tab], one of
// its tabs, or else its default tab or its first; page, or cursor for a
// table that pages by cursor; and per_page, one of its page sizes. What the
// table doesn't allow, it leaves out.
func (r *Resource[M, U]) Query(req *web.Request) schema.TableQuery {
	values := req.URL.Query()
	query := schema.TableQuery{
		Filters:       map[string]schema.FilterValue{},
		SearchColumns: map[string]string{},
		Sort:          []schema.SortLevel{},
	}
	if search := strings.TrimSpace(values.Get("search")); search != "" && len(r.searchable) > 0 {
		query.Search = &search
	}
	for name := range strings.SplitSeq(values.Get("sort"), ",") {
		column, descending := strings.CutPrefix(name, "-")
		if slices.Contains(r.sortable, column) {
			query.Sort = append(query.Sort, schema.SortLevel{Name: column, Descending: descending})
		}
	}
	if len(query.Sort) == 0 {
		table := r.declared.Table
		if table.DefaultSort != nil {
			query.Sort = append(query.Sort, schema.SortLevel{Name: table.DefaultSort.Column, Descending: table.DefaultSort.Descending})
		}
		for _, level := range table.DefaultSortThen {
			query.Sort = append(query.Sort, schema.SortLevel{Name: level.Column, Descending: level.Descending})
		}
	}
	setsFilters := false
	for _, filter := range r.filters {
		if value, ok := filterValue(values, filter.Name); ok {
			query.Filters[filter.Name] = value
		}
	}
	for key := range values {
		if strings.HasPrefix(key, "filter[") && !strings.HasPrefix(key, "filter["+tabFilter+"]") {
			setsFilters = true
		}
	}
	if !setsFilters {
		for _, filter := range r.filters {
			if filter.Default != nil {
				query.Filters[filter.Name] = *filter.Default
			}
		}
	}
	if tab, ok := r.openTab(values.Get("filter[" + tabFilter + "]")); ok {
		query.Filters[tabFilter] = schema.FilterValue{Value: tab.Name}
	}
	if r.cursor {
		if cursor := values.Get("cursor"); cursor != "" {
			query.Cursor = &cursor
		}
	} else {
		page, _ := strconv.ParseInt(values.Get("page"), 10, 64)
		query.Page = new(max(page, 1))
	}
	perPage, _ := strconv.Atoi(values.Get("per_page"))
	if !slices.Contains(r.pageSizes, perPage) {
		perPage = r.pageSizes[0]
	}
	query.PerPage = new(int64(perPage))

	return query
}

// tabFilter is the key of the open tab among a list's filters, as
// filter[tab] names it.
const tabFilter = "tab"

// openTab returns the tab named name, or else the table's default tab or
// its first, and false for a table without tabs.
func (r *Resource[M, U]) openTab(name string) (bind.Tab, bool) {
	if len(r.tabs) == 0 {
		return bind.Tab{}, false
	}
	if named := slices.IndexFunc(r.tabs, func(tab bind.Tab) bool { return tab.Name == name }); named >= 0 {
		return r.tabs[named], true
	}
	if r.declared.Table.DefaultTab != nil {
		if named := slices.IndexFunc(r.tabs, func(tab bind.Tab) bool { return tab.Name == *r.declared.Table.DefaultTab }); named >= 0 {
			return r.tabs[named], true
		}
	}

	return r.tabs[0], true
}

// filterValue returns the value of the filter name in a query string:
// filter[name]=value for one, and filter[name][]=value for a list.
func filterValue(values url.Values, name string) (schema.FilterValue, bool) {
	key := "filter[" + name + "]"
	if list, ok := values[key+"[]"]; ok {
		return schema.FilterValue{Values: list}, true
	}
	if values.Has(key) {
		return schema.FilterValue{Value: strings.TrimSpace(values.Get(key))}, true
	}

	return schema.FilterValue{}, false
}

// Index returns the page of records that query asks for, within the
// resource's scope: those whose searchable columns contain each word of the
// search, that its filters and its open tab keep, in the sort's order and
// then the ID's, in the direction of the sort's last level, so that a page
// holds the same records each time, each with its route key, the table's
// columns and the counts that they show alone.
func (r *Resource[M, U]) Index(req *web.Request, query schema.TableQuery) (Listing, error) {
	builder := r.scoped(req)
	if len(r.counts) > 0 {
		builder = builder.WithCount(slices.Compact(slices.Sorted(maps.Values(r.counts)))...)
	}
	if query.Search != nil {
		builder = bind.Search(req, builder, r.searchable, *query.Search)
	}
	for _, filter := range r.filters {
		if value, ok := query.Filters[filter.Name]; ok {
			builder = bind.Constrain(builder, filter.Constrain(value))
		}
	}
	if value, ok := query.Filters[tabFilter]; ok {
		if tab, ok := r.openTab(value.Value); ok {
			builder = bind.Constrain(builder, tab.Constraints)
		}
	}
	var sorted []string
	descending := false
	for _, level := range query.Sort {
		if slices.Contains(sorted, level.Name) {
			continue
		}
		sorted = append(sorted, level.Name)
		descending = level.Descending
		relation, counts := r.counts[level.Name]
		switch {
		case counts && level.Descending:
			builder = builder.OrderByCountDesc(relation)
		case counts:
			builder = builder.OrderByCount(relation)
		case !r.cursor:
			builder = bind.OrderBy(req, builder, level.Name, level.Descending)
		case level.Descending:
			// A cursor pages by the columns' own values, which a nulls-last
			// key isn't.
			builder = builder.OrderByDesc(level.Name)
		default:
			builder = builder.OrderBy(level.Name)
		}
	}
	switch {
	case slices.Contains(sorted, r.keyColumn):
	case descending:
		builder = builder.OrderByDesc(r.keyColumn)
	default:
		builder = builder.OrderBy(r.keyColumn)
	}

	page := req.Page(int(*query.PerPage))
	if r.cursor {
		paginator, err := builder.CursorPaginate(req, page)
		if err != nil {
			return Listing{}, err
		}
		records := &schema.CursorPaginator{}
		rows, err := r.listed(paginator.WithQueryString(), paginator.Items(), records, &records.Data)

		return Listing{Records: schema.Records{Cursor: records}, Rows: rows}, err
	}
	paginator, err := builder.Paginate(req, page)
	if err != nil {
		return Listing{}, err
	}
	records := &schema.Paginator{}
	rows, err := r.listed(paginator.WithQueryString(), paginator.Items(), records, &records.Data)

	return Listing{Records: schema.Records{Paginator: records}, Rows: rows}, err
}

// listed writes paginator, a page of items, into records, as the list's
// records prop sends it, with each of its data, the page's records, as the
// browser receives it, its route key and the table's columns alone, and
// returns the items as the list's rows.
func (r *Resource[M, U]) listed(paginator any, items []M, records any, data *[]schema.ResourceRecord) ([]any, error) {
	encoded, err := json.Marshal(paginator)
	if err != nil {
		return nil, err
	}
	if err := json.Unmarshal(encoded, records); err != nil {
		return nil, err
	}
	for i, record := range *data {
		if err := toWire(record); err != nil {
			return nil, err
		}
		(*data)[i] = project(record, r.indexColumns)
	}
	rows := make([]any, len(items))
	for i := range items {
		rows[i] = &items[i]
	}

	return rows, nil
}

// project returns the attributes of record that columns name, those that it
// holds.
func project(record schema.ResourceRecord, columns []string) schema.ResourceRecord {
	projected := schema.ResourceRecord{}
	for _, column := range columns {
		if value, ok := record[column]; ok {
			projected[column] = value
		}
	}

	return projected
}

// Find returns the record whose route key is key, within the resource's
// scope.
func (r *Resource[M, U]) Find(ctx context.Context, key string) (any, error) {
	record, err := r.scoped(ctx).FromRouteBy(routeValue{ctx, key}, "record", r.routeKey)
	if err != nil {
		return nil, err
	}

	return &record, r.loadLinks(ctx, &record)
}

// loadLinks loads the belongs-to-many relationships that record's form
// fields choose the records of.
func (r *Resource[M, U]) loadLinks(ctx context.Context, record *M) error {
	var relations []string
	for _, input := range r.inputs {
		if input.Link != nil {
			relations = append(relations, input.Link.Relation)
		}
	}
	if len(relations) == 0 {
		return nil
	}

	return model.Load(ctx, record, relations...)
}

// routeValue is a route key as model.FromRouteBy reads a route parameter,
// parsed into its column's type.
type routeValue struct {
	context.Context
	key string
}

// PathValue returns the route key, whichever parameter asks for it.
func (v routeValue) PathValue(string) string {
	return v.key
}

// Attributes returns the record as its edit and View pages receive it for
// the user on ctx: its route key, its title attribute and the form's fields
// that they may see, by their columns, as MutateBeforeFill changes them, a
// key past JavaScript's exact integers as its text, and its version, which
// every user's page gives alike.
func (r *Resource[M, U]) Attributes(ctx context.Context, record any) (schema.ResourceRecord, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	stored := record.(*M)
	attributes, err := r.editAttributes(stored)
	if err != nil {
		return nil, err
	}
	// A save compares the stored record's version, whatever the page shows.
	version, err := r.versionOf(stored, attributes)
	if err != nil {
		return nil, err
	}
	if r.mutateBeforeFill != nil {
		filled := *stored
		data := newFormData(&filled, r.inputs, nil)
		if err := r.mutateBeforeFill(ctx, data, stored); err != nil {
			return nil, err
		}
		if data.err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeFill: %w", r.labels.Slug, data.err)
		}
		if attributes, err = r.editAttributes(&filled); err != nil {
			return nil, err
		}
	}
	access.Hide(attributes)
	encoded, err := json.Marshal(version)
	if err != nil {
		return nil, err
	}
	attributes["version"] = jsontext.Value(encoded)

	return attributes, nil
}

// editAttributes returns the record's route key, its title attribute and its
// form's fields.
func (r *Resource[M, U]) editAttributes(record *M) (schema.ResourceRecord, error) {
	all, err := wireRecord(record)
	if err != nil {
		return nil, err
	}
	columns := []string{r.routeKey}
	if r.titleColumn != "" {
		columns = append(columns, r.titleColumn)
	}
	for _, input := range r.inputs {
		columns = append(columns, input.Field.Column)
	}
	projected := project(all, columns)
	for _, input := range r.inputs {
		if input.Format == nil {
			continue
		}
		formatted, err := input.Format(projected[input.Field.Column])
		if err != nil {
			return nil, err
		}
		if formatted == nil {
			delete(projected, input.Field.Column)
		} else {
			projected[input.Field.Column] = formatted
		}
	}

	return projected, nil
}

// AuthorizeViewAny returns nil when the user may list the resource's
// records, or the policy's denial.
func (r *Resource[M, U]) AuthorizeViewAny(ctx context.Context) error {
	return authorizeWith(ctx, r.policy.ViewAny)
}

// AuthorizeCreate returns nil when the user may create a record, or the
// policy's denial.
func (r *Resource[M, U]) AuthorizeCreate(ctx context.Context) error {
	return authorizeWith(ctx, r.policy.Create)
}

// Authorize returns nil when the user may view, update or delete record, or
// the policy's denial, with the status and message that the policy gives it.
// A policy without View lets the users view the records they may update.
func (r *Resource[M, U]) Authorize(ctx context.Context, ability schema.RecordAbility, record any) error {
	var of func(*M) auth.Ability[U]
	switch ability {
	case schema.RecordAbilityView:
		of = r.policy.View
		if of == nil {
			of = r.policy.Update
		}
	case schema.RecordAbilityUpdate:
		of = r.policy.Update
	case schema.RecordAbilityDelete:
		of = r.policy.Delete
	default:
		return fmt.Errorf("halogen: %q is no record ability", ability)
	}
	if of == nil {
		return nil
	}

	return auth.Authorize(ctx, of(record.(*M)))
}

// authorizeWith returns what ability, if any, decides for the user.
func authorizeWith[U any](ctx context.Context, ability func() auth.Ability[U]) error {
	if ability == nil {
		return nil
	}

	return auth.Authorize(ctx, ability())
}
