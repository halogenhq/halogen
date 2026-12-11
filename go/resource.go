package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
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
// policies write them. An ability that a policy leaves out allows everyone
// whom the panel lets in.
type Policy[M any, U auth.Authenticatable] struct {
	ViewAny func() auth.Ability[U]
	Create  func() auth.Ability[U]
	View    func(record *M) auth.Ability[U]
	Update  func(record *M) auth.Ability[U]
	Delete  func(record *M) auth.Ability[U]
}

// Resource is a model's pages in a panel: its list, and its create and edit
// pages, for the users of type U. Its slug and labels derive from the
// model's name by the contract's naming rule, "products" and "product" for
// Product, unless it sets its own.
//
// Go infers neither type parameter from the resource's setters, so a
// resource names both:
//
//	halogen.NewResource[models.Product, models.User]()
type Resource[M any, U auth.Authenticatable] struct {
	labels Labels
	policy Policy[M, U]
	form   func(probe *bind.Probe, p *M) (bind.Form, error)
	table  func(probe *bind.Probe, p *M) (bind.Table, error)

	// What Boot resolves, once.
	booted     bool
	bootErr    error
	keyColumn  string
	routeKey   string
	declared   schema.Resource
	inputs     []bind.Input
	sortable   []string
	searchable []string
	pageSizes  []int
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
	model := reflect.TypeFor[M]()
	key, err := keyColumn(model)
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

	r.inputs, r.sortable, r.searchable, r.pageSizes = form.Inputs, table.Sortable, table.Searchable, table.PageSizes
	r.declared = schema.Resource{
		Slug:               r.labels.Slug,
		ModelLabel:         r.labels.ModelLabel,
		PluralModelLabel:   r.labels.PluralModelLabel,
		NavigationLabel:    r.labels.NavigationLabel,
		RecordRouteKeyName: r.routeKey,
		Form:               form.Schema,
		Table:              table.Schema,
	}

	return problems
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

// NavigationItem returns the resource's item in the navigation of the panel
// whose resources are under base, such as /admin.
func (r *Resource[M, U]) NavigationItem(base string) schema.NavigationItem {
	url := base + "/" + r.labels.Slug

	return schema.NavigationItem{Label: r.labels.NavigationLabel, URL: url, ActivePattern: url + "*"}
}

// Declared returns the resource's schema.
func (r *Resource[M, U]) Declared() schema.Resource {
	return r.declared
}

// Query returns the list's query that req's query string asks for: search,
// which the table's searchable columns take, sort, a comma-separated list of
// its sortable columns, each -column from the highest value down, page, and
// per_page, one of its page sizes. What the table doesn't allow, it leaves
// out.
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
	page, _ := strconv.ParseInt(values.Get("page"), 10, 64)
	query.Page = new(max(page, 1))
	perPage, _ := strconv.Atoi(values.Get("per_page"))
	if !slices.Contains(r.pageSizes, perPage) {
		perPage = r.pageSizes[0]
	}
	query.PerPage = new(int64(perPage))

	return query
}

// Index returns the page of records that query asks for: those whose
// searchable columns contain the search, in the sort's order and then the
// ID's, so that a page holds the same records each time.
func (r *Resource[M, U]) Index(req *web.Request, query schema.TableQuery) (Listing, error) {
	builder := model.Query[M]()
	if query.Search != nil && len(r.searchable) > 0 {
		pattern := "%" + *query.Search + "%"
		builder = builder.WhereGroup(func(group *model.Builder[M]) *model.Builder[M] {
			for _, column := range r.searchable {
				group = group.OrWhereLike(column, pattern, false)
			}
			return group
		})
	}
	for _, level := range query.Sort {
		if level.Descending {
			builder = builder.OrderByDesc(level.Name)
		} else {
			builder = builder.OrderBy(level.Name)
		}
	}
	builder = builder.OrderBy(r.keyColumn)

	page := req.Page(int(*query.PerPage))
	paginator, err := builder.Paginate(req, page)
	if err != nil {
		return Listing{}, err
	}
	encoded, err := json.Marshal(paginator.WithQueryString())
	if err != nil {
		return Listing{}, err
	}
	var listing Listing
	if err := json.Unmarshal(encoded, &listing.Records); err != nil {
		return Listing{}, err
	}
	for _, record := range listing.Records.Data {
		if err := toWire(record); err != nil {
			return Listing{}, err
		}
	}
	for i := range paginator.Items() {
		listing.Rows = append(listing.Rows, &paginator.Items()[i])
	}

	return listing, nil
}

// Find returns the record whose route key is the route parameter param.
func (r *Resource[M, U]) Find(req *web.Request, param string) (any, error) {
	record, err := model.Query[M]().FromRouteBy(req, param, r.routeKey)
	if err != nil {
		return nil, err
	}

	return &record, nil
}

// Attributes returns the record's attributes, by their columns, with a key
// past JavaScript's exact integers as its text.
func (r *Resource[M, U]) Attributes(record any) (schema.ResourceRecord, error) {
	return wireRecord(record)
}

// Store validates the request's input against the form's fields that the
// create page writes, and creates a record of them. A column that the form
// doesn't write takes its field's zero value, or the database's default when
// the model tags the field db:",default", as model.Create writes a record.
func (r *Resource[M, U]) Store(req *web.Request) (any, error) {
	record := new(M)
	if _, err := r.fill(req, record, OperationCreate); err != nil {
		return nil, err
	}

	return record, model.Create(req, record)
}

// Update validates the request's input against the form's fields that the
// edit page writes, and writes them to record.
func (r *Resource[M, U]) Update(req *web.Request, record any) error {
	values, err := r.fill(req, record.(*M), OperationEdit)
	if err != nil {
		return err
	}

	return model.Update(req, record.(*M), values)
}

// Delete deletes record.
func (r *Resource[M, U]) Delete(ctx context.Context, record any) error {
	return model.Delete(ctx, record.(*M))
}

// fill validates the request's input and sets record's fields that
// the form writes on operation, from a scratch record that the input binds
// to: a field that the form doesn't write, such as the ID or a column of no
// field, never reaches record, whatever the request sends. It returns the
// values it set, by their columns.
func (r *Resource[M, U]) fill(req *web.Request, record *M, operation Operation) (db.Values, error) {
	scratch := reflect.ValueOf(new(M))
	var rules []validation.FieldRules
	var written []bind.Input
	for _, input := range r.inputs {
		if !input.Writes(operation) {
			continue
		}
		written = append(written, input)
		rules = append(rules, fieldRules{field: input.Field.In(scratch), rules: input.RulesOn(operation), label: strings.ToLower(input.Label)})
	}
	if err := req.ValidateInto(scratch.Interface(), rules...); err != nil {
		return nil, err
	}

	target := reflect.ValueOf(record).Elem()
	values := db.Values{}
	for _, input := range written {
		value := scratch.Elem().FieldByIndex(input.Field.Index)
		target.FieldByIndex(input.Field.Index).Set(value)
		values[input.Field.Column] = value.Interface()
	}

	return values, nil
}

// fieldRules are a form field's validation rules, as Laravel's validator
// takes them.
type fieldRules struct {
	field any
	rules []validation.Rule
	label string
}

// FieldSpec returns the field's pointer, rules and label.
func (f fieldRules) FieldSpec() (ptr any, rules []validation.Rule, label, invalid string) {
	return f.field, f.rules, f.label, ""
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
func (r *Resource[M, U]) Authorize(ctx context.Context, ability schema.RecordAbility, record any) error {
	var of func(*M) auth.Ability[U]
	switch ability {
	case schema.RecordAbilityView:
		of = r.policy.View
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
