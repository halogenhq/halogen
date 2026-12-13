package table

import (
	"bytes"
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// emptyOption is the value of a select filter's choice that keeps the
// records without a value.
const emptyOption = "__empty"

// Filter is a filter of a table, which ?filter[name]= sets, such as a
// [TernaryFilter].
type Filter interface {
	// bind resolves the filter's column over probe and returns its schema and
	// what it keeps the list to.
	bind(probe *bind.Probe) (schema.Filter, bind.Filter, error)
	// adjustment returns what the bound filter changes for each request.
	adjustment() bind.TableAdjustment
	// key returns the key that Name sets, or "" for the default.
	key() string
}

// filter is what every filter shares: its column, its label, from a
// catalog or not, and the props that its renderer reads.
type filter struct {
	ptr      any
	name     string
	label    string
	labelKey *i18n.Label
	props    []prop
}

func (f *filter) key() string { return f.name }

// adjustment returns the filter's label from a catalog, which reads in each
// request's locale.
func (f *filter) adjustment() bind.TableAdjustment {
	return bind.TableAdjustment{Part: bind.TableFilter, Label: messageOf(f.labelKey)}
}

// columnOf returns column when the filter keeps a column of its own, or ""
// for one that keeps a relationship or a query.
func columnOf(own bool, column string) string {
	if !own {
		return ""
	}

	return column
}

// prop is a prop of a filter's schema, in the order its setter set it.
type prop struct {
	name  string
	value any
}

// set sets the prop name to value, in place of an earlier value.
func (f *filter) set(name string, value any) {
	f.props = slices.DeleteFunc(f.props, func(p prop) bool { return p.name == name })
	f.props = append(f.props, prop{name: name, value: value})
}

// schema returns the filter's schema as its renderer component reads it.
func (f *filter) schema(component, name, label string) (schema.Filter, error) {
	filter := schema.Filter{Component: component, Name: name, Label: label, Props: map[string]jsontext.Value{}}
	for _, prop := range f.props {
		encoded, err := json.Marshal(prop.value)
		if err != nil {
			return filter, fmt.Errorf("the %s filter's %s: %w", name, prop.name, err)
		}
		filter.Props[prop.name] = encoded
	}

	return filter, nil
}

// TernaryFilter keeps the records whose bool column is true or false, or
// whose nullable column holds a value or none, or those of a query of its
// own for each, with a third choice that keeps them all.
type TernaryFilter struct {
	filter

	query *bind.Callback
	scope func(ctx context.Context, query any, value bool) (any, error)
}

// NewTernaryFilter returns a filter of the column of field, a pointer to a
// field of the probe that the resource's table function receives: a bool
// column, which it keeps true or false, or a nullable one, which it keeps
// with a value or without:
//
//	table.NewTernaryFilter(&p.Featured)
func NewTernaryFilter[V any](field *V) *TernaryFilter {
	return &TernaryFilter{filter: filter{ptr: field}}
}

// NewQueryTernaryFilter returns a filter named name, its key in
// ?filter[name]=, which keeps the records of the query that QueryFunc
// returns for yes or for no, such as the posts that readers answered:
//
//	table.NewQueryTernaryFilter("has_comments").QueryFunc(hasComments)
func NewQueryTernaryFilter(name string) *TernaryFilter {
	return &TernaryFilter{filter: filter{name: name}}
}

// QueryFunc sets the query of a filter that NewQueryTernaryFilter returns:
// what narrow returns from the list's query for the user and the choice,
// true for yes and false for no.
//
// The resource checks M and U against its own when the panel registers.
func (f *TernaryFilter) QueryFunc[M any, U any](narrow func(query *model.Builder[M], user *U, value bool) *model.Builder[M]) *TernaryFilter {
	f.query = &bind.Callback{Model: reflect.TypeFor[M](), User: reflect.TypeFor[U]()}
	f.scope = func(ctx context.Context, query any, value bool) (any, error) {
		return narrow(query.(*model.Builder[M]), auth.User[U](ctx), value), nil
	}

	return f
}

// Name sets the filter's key in the query string, ?filter[name]=, in place
// of its column's name.
func (f *TernaryFilter) Name(name string) *TernaryFilter {
	f.name = name

	return f
}

// AlwaysVisible shows the filter whatever the user chooses. Once one of a
// table's filters is always visible, each of the others shows as the user
// adds it from an "Add filter" menu, or while it filters the list.
func (f *TernaryFilter) AlwaysVisible() *TernaryFilter {
	f.set("alwaysOn", true)

	return f
}

// Label sets the filter's label in place of the one its column's name
// gives: words, or a catalog's label, which reads in the request's locale.
func (f *TernaryFilter) Label[T i18n.Words](label T) *TernaryFilter {
	f.label, f.labelKey = wordsOf(label)

	return f
}

// Placeholder sets the label of the choice that keeps every record.
func (f *TernaryFilter) Placeholder(placeholder string) *TernaryFilter {
	f.set("placeholder", placeholder)

	return f
}

// TrueLabel sets the label of the choice that keeps the true records.
func (f *TernaryFilter) TrueLabel(label string) *TernaryFilter {
	f.set("trueLabel", label)

	return f
}

// FalseLabel sets the label of the choice that keeps the false records.
func (f *TernaryFilter) FalseLabel(label string) *TernaryFilter {
	f.set("falseLabel", label)

	return f
}

// Default keeps the records that are value while the query string sets none
// of the table's filters, as when the list first opens.
func (f *TernaryFilter) Default(value bool) *TernaryFilter {
	f.set("default", ternary(value))

	return f
}

func ternary(value bool) string {
	if value {
		return "1"
	}

	return "0"
}

// choice returns the choice that a ternary filter's value makes, and false
// for one that keeps every record.
func choice(value schema.FilterValue) (keep, ok bool) {
	switch value.Value {
	case "1", "true":
		return true, true
	case "0", "false":
		return false, true
	}

	return false, false
}

func (f *TernaryFilter) bind(probe *bind.Probe) (schema.Filter, bind.Filter, error) {
	if f.ptr == nil {
		return f.bindQuery()
	}
	if f.scope != nil {
		return schema.Filter{}, bind.Filter{}, errors.New("a ternary filter of a column keeps its values: drop QueryFunc, or name a filter of a query with NewQueryTernaryFilter")
	}
	field, err := probe.Resolve(f.ptr)
	if err != nil {
		return schema.Filter{}, bind.Filter{}, err
	}
	kind := field.Type.Kind()
	checksNull := kind == reflect.Pointer && field.Type.Elem().Kind() != reflect.Bool
	if kind != reflect.Bool && kind != reflect.Pointer {
		return schema.Filter{}, bind.Filter{}, fmt.Errorf("the %s ternary filter keeps a column whose type %s is neither a bool nor nullable", field.Column, field.Type)
	}
	label := f.label
	if label == "" {
		label = field.Label()
	}
	filter, err := f.schema("TernaryFilter", field.Column, label)
	bound := bind.Filter{
		Name:    field.Column,
		Column:  field.Column,
		Default: defaultOf(f.props),
		Constrain: func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			keep, ok := choice(value)
			switch {
			case !ok:
				return nil, nil
			case checksNull && keep:
				return []bind.Constraint{{Column: field.Column, Op: bind.ConstraintNotNull}}, nil
			case checksNull:
				return []bind.Constraint{{Column: field.Column, Op: bind.ConstraintNull}}, nil
			}
			return []bind.Constraint{{Column: field.Column, Op: bind.ConstraintEq, Values: []any{keep}}}, nil
		},
	}

	return filter, bound, err
}

// bindQuery binds a ternary filter of a query of its own.
func (f *TernaryFilter) bindQuery() (schema.Filter, bind.Filter, error) {
	label := cmp.Or(f.label, bind.Field{Column: f.name}.Label())
	filter, err := f.schema("TernaryFilter", f.name, label)
	scope := f.scope
	bound := bind.Filter{
		Name:         f.name,
		Default:      defaultOf(f.props),
		Query:        f.query,
		WithoutQuery: scope == nil,
		Constrain: func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			keep, ok := choice(value)
			if !ok {
				return nil, nil
			}
			return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query any) (any, error) {
				return scope(ctx, query, keep)
			}}}, nil
		},
	}
	if f.name == "" {
		err = errors.Join(err, errors.New("a ternary filter of a query has no name, its key in ?filter[name]="))
	}

	return filter, bound, err
}

// SelectFilter keeps the records whose column holds the chosen option, or
// one of the chosen options, or that relate the chosen record.
type SelectFilter struct {
	filter

	options      []string
	multiple     bool
	emptyOption  bool
	relationship func(probe *bind.Probe) (relationshipFilter, error)
	// narrow and narrowed are QueryFunc's function and the records it
	// narrows a query of.
	narrow   func(ctx context.Context, query any) any
	narrowed reflect.Type
	// hasUser reports whether the request on ctx has a user of QueryFunc's
	// type, whom its function narrows the related records for.
	hasUser func(ctx context.Context) bool
	// optionLabel and labelled are OptionLabelFunc's function and the
	// records it labels.
	optionLabel func(record any) string
	labelled    reflect.Type
}

// relationshipFilter is a select filter's belongs-to relationship: the
// foreign key it keeps, and the related records it offers.
type relationshipFilter struct {
	name, foreignKey, title string
	related                 reflect.Type
	records                 bind.Records
	// offered, for a filter whose QueryFunc narrows the related records,
	// returns the subquery of their keys for the request on ctx, none for a
	// guest.
	offered func(ctx context.Context) *db.Query
}

// NewSelectFilter returns a filter of the column of field, a pointer to a
// field of the probe that the resource's table function receives, which
// offers the options that Options gives:
//
//	table.NewSelectFilter(&p.Status).Options(form.Option("draft", "Draft"))
func NewSelectFilter[V any](field *V) *SelectFilter {
	return &SelectFilter{filter: filter{ptr: field}}
}

// NewRelationshipSelectFilter returns a filter of the records whose
// belongs-to relationship, a pointer to the probe's field of it, relates the
// chosen record, which it shows by its titleColumn:
//
//	table.NewRelationshipSelectFilter(&p.Author, "name").Searchable()
func NewRelationshipSelectFilter[R any](relation **R, titleColumn string) *SelectFilter {
	f := &SelectFilter{}
	f.relationship = func(probe *bind.Probe) (relationshipFilter, error) {
		found, err := probe.Relation(relation)
		if err != nil {
			return relationshipFilter{}, err
		}
		if found.Kind != "belongs_to" {
			return relationshipFilter{}, fmt.Errorf("the %s relationship's kind is %s, which a select filter can't keep yet: it keeps a belongs_to", found.Name, found.Kind)
		}
		choices := bind.Choices[R]{Title: titleColumn}
		if f.narrow != nil {
			if f.narrowed != reflect.TypeFor[R]() {
				return relationshipFilter{}, fmt.Errorf("the filter's QueryFunc narrows a query of %s, but the %s relationship's records are %s", f.narrowed, found.Name, reflect.TypeFor[R]())
			}
			choices.Narrow = func(ctx context.Context, query *model.Builder[R]) *model.Builder[R] {
				return f.narrow(ctx, query).(*model.Builder[R])
			}
		}
		if f.optionLabel != nil {
			if f.labelled != reflect.TypeFor[R]() {
				return relationshipFilter{}, fmt.Errorf("the filter's OptionLabelFunc labels records of %s, but the %s relationship's records are %s", f.labelled, found.Name, reflect.TypeFor[R]())
			}
			choices.Label = func(record *R) string { return f.optionLabel(record) }
		}
		records, err := bind.NewRecords(choices)
		if err != nil {
			return relationshipFilter{}, err
		}
		filter := relationshipFilter{name: found.Name, foreignKey: found.ForeignKey, title: titleColumn, related: reflect.TypeFor[R](), records: records}
		if f.narrow != nil {
			filter.offered = func(ctx context.Context) *db.Query {
				query := model.Query[R]()
				if !f.hasUser(ctx) {
					return query.WhereRaw("1 = 0").Select(found.OwnerKey)
				}
				return f.narrow(ctx, query).(*model.Builder[R]).Select(found.OwnerKey)
			}
		}

		return filter, nil
	}

	return f
}

// QueryFunc narrows the related records that a relationship's filter
// offers, for the user, such as the writers among the staff. The filter
// keeps the records related to a chosen record among those alone, and a
// guest, who is offered none, no record:
//
//	table.NewRelationshipSelectFilter(&p.Author, "name").
//		QueryFunc(func(query *model.Builder[models.User], _ *models.User) *model.Builder[models.User] {
//			return query.WhereIn("role", []models.Role{models.RoleAuthor, models.RoleContributor})
//		})
func (f *SelectFilter) QueryFunc[R, U any](narrow func(query *model.Builder[R], user *U) *model.Builder[R]) *SelectFilter {
	f.narrowed = reflect.TypeFor[R]()
	f.narrow = func(ctx context.Context, query any) any {
		user := auth.User[U](ctx)
		return query.(*model.Builder[R]).Scope(func(b *model.Builder[R]) *model.Builder[R] { return narrow(b, user) })
	}
	f.hasUser = func(ctx context.Context) bool { return auth.User[U](ctx) != nil }

	return f
}

// OptionLabelFunc labels each related record that a relationship's filter
// offers, and its chip, by label, in place of its title column.
func (f *SelectFilter) OptionLabelFunc[R any](label func(record *R) string) *SelectFilter {
	f.labelled = reflect.TypeFor[R]()
	f.optionLabel = func(record any) string { return label(record.(*R)) }

	return f
}

// Name sets the filter's key in the query string, ?filter[name]=, in place
// of its column's name.
func (f *SelectFilter) Name(name string) *SelectFilter {
	f.name = name

	return f
}

// AlwaysVisible shows the filter whatever the user chooses. Once one of a
// table's filters is always visible, each of the others shows as the user
// adds it from an "Add filter" menu, or while it filters the list.
func (f *SelectFilter) AlwaysVisible() *SelectFilter {
	f.set("alwaysOn", true)

	return f
}

// Label sets the filter's label in place of the one its column's name
// gives: words, or a catalog's label, which reads in the request's locale.
func (f *SelectFilter) Label[T i18n.Words](label T) *SelectFilter {
	f.label, f.labelKey = wordsOf(label)

	return f
}

// EnumOptions offers values, such as each constant of an enum type,
// labelled by their Label method, as form.Select's EnumOptions does:
//
//	table.NewSelectFilter(&p.Stage).EnumOptions(models.StageDraft, models.StagePublished)
func (f *SelectFilter) EnumOptions[E form.Labeled](values ...E) *SelectFilter {
	options := make([]schema.SelectOption, len(values))
	for i, value := range values {
		options[i] = form.Option(fmt.Sprint(value), value.Label())
	}

	return f.Options(options...)
}

// Options sets the options, in the order the filter shows them.
func (f *SelectFilter) Options(options ...schema.SelectOption) *SelectFilter {
	labels := bytes.NewBufferString("{")
	f.options = f.options[:0]
	for i, option := range options {
		if i > 0 {
			labels.WriteByte(',')
		}
		value, _ := json.Marshal(option.Value)
		label, _ := json.Marshal(option.Label)
		labels.Write(value)
		labels.WriteByte(':')
		labels.Write(label)
		f.options = append(f.options, option.Value)
	}
	labels.WriteByte('}')
	f.set("options", jsontext.Value(labels.Bytes()))

	return f
}

// Placeholder sets the text of the filter's select while it keeps every
// record.
func (f *SelectFilter) Placeholder(placeholder string) *SelectFilter {
	f.set("placeholder", placeholder)

	return f
}

// Multiple chooses several options, and keeps the records that hold one of
// them.
func (f *SelectFilter) Multiple() *SelectFilter {
	f.multiple = true
	f.set("multiple", true)

	return f
}

// Searchable lets the user type to narrow the options.
func (f *SelectFilter) Searchable() *SelectFilter {
	f.set("searchable", true)

	return f
}

// Preload loads a relationship's first options with the list, rather than
// as the user types.
func (f *SelectFilter) Preload() *SelectFilter {
	f.set("preload", true)

	return f
}

// EmptyOption adds a choice that keeps the records without a value, such as
// the posts without an author, which the renderer labels "None" unless
// EmptyOptionLabel says otherwise.
func (f *SelectFilter) EmptyOption() *SelectFilter {
	f.emptyOption = true
	f.set("emptyOption", true)

	return f
}

// EmptyOptionLabel sets the label of the choice that EmptyOption adds.
func (f *SelectFilter) EmptyOptionLabel(label string) *SelectFilter {
	f.set("emptyOptionLabel", label)

	return f
}

// Default keeps the records that hold value, an option's value, or for a
// multiple filter a list of them, while the query string sets none of the
// table's filters.
func (f *SelectFilter) Default(value any) *SelectFilter {
	f.set("default", value)

	return f
}

func (f *SelectFilter) bind(probe *bind.Probe) (schema.Filter, bind.Filter, error) {
	var problems []error
	if f.multiple && f.emptyOption {
		problems = append(problems, errors.New("a multiple select filter can't have an empty option"))
	}
	var name, label, column string
	var columnType reflect.Type
	var relation relationshipFilter
	if f.relationship != nil {
		found, err := f.relationship(probe)
		if err != nil {
			return schema.Filter{}, bind.Filter{}, err
		}
		relation = found
		name, column = found.name, found.foreignKey
		f.set("relationship", map[string]string{"name": found.name, "titleAttribute": found.title})
		label = f.label
		if label == "" {
			label = bind.Field{Column: found.name}.Label()
		}
	} else {
		field, err := probe.Resolve(f.ptr)
		if err != nil {
			return schema.Filter{}, bind.Filter{}, err
		}
		name, column, columnType = field.Column, field.Column, field.Type
		label = f.label
		if label == "" {
			label = field.Label()
		}
		if len(f.options) == 0 {
			problems = append(problems, fmt.Errorf("the %s select filter offers no option: call Options", name))
		}
	}
	filter, err := f.schema("SelectFilter", name, label)
	problems = append(problems, err)
	options := f.options
	choices := options
	if f.emptyOption {
		choices = append(slices.Clone(options), emptyOption)
	}
	bound := bind.Filter{
		Choices:  choices,
		Name:     name,
		Column:   columnOf(f.relationship == nil, column),
		Default:  defaultOf(f.props),
		Preloads: f.preloads(),
		Constrain: func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			if f.emptyOption && value.Value == emptyOption {
				return []bind.Constraint{{Column: column, Op: bind.ConstraintNull}}, nil
			}
			var values []any
			for _, text := range append([]string{value.Value}, value.Values...) {
				if text == "" || len(options) > 0 && !slices.Contains(options, text) {
					continue
				}
				if decoded, ok := decode(text, columnType); ok {
					values = append(values, decoded)
				}
			}
			var constraints []bind.Constraint
			switch {
			case len(values) == 0:
				return nil, nil
			case value.Values == nil:
				constraints = []bind.Constraint{{Column: column, Op: bind.ConstraintEq, Values: values}}
			default:
				constraints = []bind.Constraint{{Column: column, Op: bind.ConstraintIn, Values: values}}
			}
			if relation.offered != nil {
				constraints = append(constraints, bind.Constraint{Column: column, Op: bind.ConstraintInSub, Sub: relation.offered})
			}
			return constraints, nil
		},
	}
	if f.relationship != nil {
		bound.Related = relation.related
		bound.Options = relation.records.Options
		bound.OptionLabels = relation.records.Labels
	}

	return filter, bound, errors.Join(problems...)
}

// preloads reports whether the list page sends a relationship filter's
// first options: one that isn't searchable, or that preloads them.
func (f *SelectFilter) preloads() bool {
	if f.relationship == nil {
		return false
	}
	searchable, preload := false, false
	for _, prop := range f.props {
		searchable = searchable || prop.name == "searchable"
		preload = preload || prop.name == "preload"
	}

	return !searchable || preload
}

// decode returns text as a value of a column of type t, or text itself for
// a relationship's key, and whether it is one.
func decode(text string, t reflect.Type) (any, bool) {
	if t == nil {
		return text, true
	}
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	switch t.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		number, err := strconv.ParseInt(text, 10, 64)
		return number, err == nil
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		number, err := strconv.ParseUint(text, 10, 64)
		return number, err == nil
	case reflect.Float32, reflect.Float64:
		number, err := strconv.ParseFloat(text, 64)
		return number, err == nil
	case reflect.Bool:
		value, err := strconv.ParseBool(text)
		return value, err == nil
	}

	return text, true
}

// defaultOf returns the filter value of a filter's default prop, if any.
func defaultOf(props []prop) *schema.FilterValue {
	for _, prop := range props {
		if prop.name != "default" {
			continue
		}
		switch value := prop.value.(type) {
		case string:
			return &schema.FilterValue{Value: value}
		case []string:
			return &schema.FilterValue{Values: value}
		default:
			encoded, err := json.Marshal(value)
			if err != nil {
				return nil
			}
			var list []any
			if json.Unmarshal(encoded, &list) == nil {
				texts := make([]string, len(list))
				for i, item := range list {
					texts[i] = fmt.Sprint(item)
				}
				return &schema.FilterValue{Values: texts}
			}
			return &schema.FilterValue{Value: fmt.Sprint(value)}
		}
	}

	return nil
}
