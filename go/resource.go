package halogen

import (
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
// policies write them. An ability that a policy leaves out allows everyone
// whom the panel lets in, but View, which falls back to Update.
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
	table               func(probe *bind.Probe, p *M) (bind.Table, error)
	query               func(query *model.Builder[M], user *U) *model.Builder[M]
	owner               func(probe *bind.Probe, p *M) (bind.Field, error)
	shared              bool
	simple              bool
	version             func(probe *bind.Probe, p *M) (bind.Field, error)
	withoutVersionCheck bool
	beforeCreate        func(ctx context.Context) error
	afterCreate         func(ctx context.Context, record *M) error
	beforeSave          func(ctx context.Context, record *M) error
	afterSave           func(ctx context.Context, record *M) error

	// What Boot resolves, once.
	booted       bool
	bootErr      error
	keyColumn    string
	routeKey     string
	declared     schema.Resource
	inputs       []bind.Input
	list         bind.Table
	indexColumns []string
	ownerField   *bind.Field
	versionField *bind.Field
	updatedAt    *bind.Field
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
	r.table = func(probe *bind.Probe, p *M) (bind.Table, error) { return build(p).BindTable(probe, "") }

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
	key, err := bind.KeyColumn(modelType)
	if err != nil {
		return []error{err}
	}
	r.keyColumn, r.routeKey = key, key
	if named, ok := any(new(M)).(interface{ RouteKeyName() string }); ok {
		r.routeKey = named.RouteKeyName()
	}

	var problems []error
	probe, p := bind.NewProbe[M]()
	var form bind.Form
	if r.form != nil {
		if form, err = r.form(probe, p); err != nil {
			problems = append(problems, fmt.Errorf("its form: %w", err))
		}
	}
	var table bind.Table
	if r.table == nil {
		problems = append(problems, fmt.Errorf("it has no table: give it one with Table"))
	} else if table, err = r.table(probe, p); err != nil {
		problems = append(problems, fmt.Errorf("its table: %w", err))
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
		if user := reflect.TypeFor[U](); input.NarrowsFor != nil && input.NarrowsFor != user {
			problems = append(problems, fmt.Errorf("its %s field's QueryFunc narrows the options for a *%s, but the panel's users are %s: write it over *%s", input.Field.Column, input.NarrowsFor.Name(), user.Name(), user.Name()))
		}
		if _, ok := input.UniqueWhere.(func(*model.Builder[M]) *model.Builder[M]); input.UniqueWhere != nil && !ok {
			problems = append(problems, fmt.Errorf("its %s field's UniqueWhere narrows a query of another model than %s: write it over *model.Builder[%s]", input.Field.Column, modelType.Name(), modelType.Name()))
		}
	}

	problems = append(problems, checkCallbacks[M, U](table)...)
	r.inputs, r.list = form.Inputs, table
	// The default sort's columns are the table's to sort by, as its sortable
	// columns are.
	defaultSort := table.Schema.DefaultSortThen
	if table.Schema.DefaultSort != nil {
		defaultSort = append([]schema.DefaultSort{*table.Schema.DefaultSort}, defaultSort...)
	}
	for _, level := range defaultSort {
		if !slices.Contains(r.list.Sortable, level.Column) {
			r.list.Sortable = append(r.list.Sortable, level.Column)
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
	r.indexColumns = indexColumns(r.routeKey, table.Schema)

	return problems
}

// indexColumns returns the attributes that the list sends of each record:
// its route key, and the table's columns with the columns of their
// descriptions.
func indexColumns(routeKey string, table schema.Table) []string {
	columns := []string{routeKey}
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

// checkCallbacks returns the problems of the table's functions over the
// list's query: a filter of a query that has none, and one over another
// model or user than the resource's.
func checkCallbacks[M any, U any](table bind.Table) []error {
	var problems []error
	model, user := reflect.TypeFor[M](), reflect.TypeFor[U]()
	for _, filter := range table.Filters {
		if filter.WithoutQuery {
			problems = append(problems, fmt.Errorf("its table's %s filter applies a query that it has none of: give it one with QueryFunc", filter.Name))
		}
		if filter.Query != nil {
			problems = append(problems, filter.Query.Check("its table's "+filter.Name+" filter", model, user))
		}
	}
	for _, tab := range table.Tabs {
		if tab.Query != nil {
			problems = append(problems, tab.Query.Check("its table's "+tab.Name+" tab", model, user))
		}
	}

	return problems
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
// without the fields that their VisibleFor hides, and with those that their
// EditableFor locks read-only.
func (r *Resource[M, U]) Declared(ctx context.Context) (schema.Resource, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return schema.Resource{}, err
	}
	declared := r.declared
	declared.Form, err = bind.Defaults(ctx, r.inputs, access.Form(declared.Form))

	return declared, err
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

// Query returns the list's query that req's query string asks for, as
// contract/v1/query.schema.json reads it: search, sort, filter[name], tab,
// page or cursor, and per_page, with the table's defaults where it asks for
// none, and without what the table doesn't allow.
func (r *Resource[M, U]) Query(req *web.Request) schema.TableQuery {
	return bind.ParseQuery(req.URL.RawQuery, &r.list)
}

// Index returns the page of records that query asks for, within the
// resource's scope: those whose searchable columns contain each word of the
// search, that its filters and its open tab keep, in the sort's order and
// then the ID's, in the direction of the sort's last level, so that a page
// holds the same records each time, each with its route key and what the
// table's columns show, and the chips that say what its filters keep.
func (r *Resource[M, U]) Index(req *web.Request, query schema.TableQuery) (Listing, error) {
	builder, err := bind.List(req, r.scoped(req), &r.list, query, r.keyColumn)
	if err != nil {
		return Listing{}, err
	}
	indicators, err := r.filterIndicators(req, query)
	if err != nil {
		return Listing{}, err
	}
	page := req.Page(int(*query.PerPage))
	switch {
	case r.list.Cursor:
		paginator, err := builder.CursorPaginate(req, page)
		if err != nil {
			return Listing{}, err
		}
		records := &schema.CursorPaginator{}
		rows, err := r.listed(paginator.WithQueryString(), paginator.Items(), records, &records.Data)

		return Listing{Records: schema.Records{Cursor: records}, Rows: rows, FilterIndicators: indicators}, err
	case r.list.Simple:
		paginator, err := builder.SimplePaginate(req, page)
		if err != nil {
			return Listing{}, err
		}
		records := &schema.SimplePaginator{}
		rows, err := r.listed(paginator.WithQueryString(), paginator.Items(), records, &records.Data)

		return Listing{Records: schema.Records{Simple: records}, Rows: rows, FilterIndicators: indicators}, err
	}
	paginator, err := builder.Paginate(req, page)
	if err != nil {
		return Listing{}, err
	}
	records := &schema.Paginator{}
	rows, err := r.listed(paginator.WithQueryString(), paginator.Items(), records, &records.Data)

	return Listing{Records: schema.Records{Paginator: records}, Rows: rows, FilterIndicators: indicators}, err
}

// filterIndicators returns the chips that say what query's filters keep, by
// filter, of those that give them.
func (r *Resource[M, U]) filterIndicators(ctx context.Context, query schema.TableQuery) (map[string][]schema.FilterIndicator, error) {
	indicators := map[string][]schema.FilterIndicator{}
	for _, filter := range r.list.Filters {
		value, ok := query.Filters[filter.Name]
		if !ok || filter.Indicators == nil {
			continue
		}
		chips, err := filter.Indicators(ctx, value)
		if err != nil {
			return nil, err
		}
		if len(chips) > 0 {
			indicators[filter.Name] = chips
		}
	}

	return indicators, nil
}

// TabCounts returns how many records each tab that counts them keeps within
// the resource's scope, by tab, each counted with the tab's constraints
// alone.
func (r *Resource[M, U]) TabCounts(ctx context.Context) (map[string]int64, error) {
	counts := map[string]int64{}
	for _, tab := range r.list.Tabs {
		if !tab.BadgeCount {
			continue
		}
		builder, err := bind.Constrain(ctx, r.scoped(ctx), tab.Constraints)
		if err != nil {
			return nil, err
		}
		count, err := builder.Count(ctx)
		if err != nil {
			return nil, err
		}
		counts[tab.Name] = int64(count)
	}

	return counts, nil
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
		(*data)[i] = r.list.Row(&items[i], record, r.indexColumns)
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
// the user on ctx: its route key and the form's fields that they may see,
// by their columns, a key past JavaScript's exact integers as its text, and
// its version, which every user's page gives alike.
func (r *Resource[M, U]) Attributes(ctx context.Context, record any) (schema.ResourceRecord, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	attributes, err := r.editAttributes(record.(*M))
	if err != nil {
		return nil, err
	}
	version, err := r.versionOf(record.(*M), attributes)
	if err != nil {
		return nil, err
	}
	access.Hide(attributes)
	encoded, err := json.Marshal(version)
	if err != nil {
		return nil, err
	}
	attributes["version"] = jsontext.Value(encoded)

	return attributes, nil
}

// editAttributes returns the record's route key and its form's fields.
func (r *Resource[M, U]) editAttributes(record *M) (schema.ResourceRecord, error) {
	all, err := wireRecord(record)
	if err != nil {
		return nil, err
	}
	columns := []string{r.routeKey}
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
