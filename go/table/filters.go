package table

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"math"
	"reflect"
	"slices"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// The choice of the records without a value.
const emptyChoice = "__empty"

// Filter is a filter of a table, which ?filter[name]= sets, such as a
// [TernaryFilter].
type Filter interface {
	bind(probe *bind.Probe) (schema.Filter, bind.Filter, error)
	adjustment() bind.TableAdjustment
	// "" for the default.
	key() string
	declaredAt() callsite.Site
	ability() *bind.Ability
}

type filter struct {
	site     callsite.Site
	ptr      any
	name     string
	label    string
	labelKey *i18n.Label
	// The column whose name labels a filter that sets no label, which the
	// panel's attribute map may word, as the filter binds it.
	attribute  string
	texts      texts
	alwaysOn   bool
	promoted   bool
	visibleFor *bind.Ability
}

func newFilter(name string) filter { return filter{site: callsite.Here(), name: name} }

func newFieldFilter(ptr any) filter { return filter{site: callsite.Here(), ptr: ptr} }

func (f *filter) declaredAt() callsite.Site { return f.site }

func (f *filter) key() string { return f.name }

func (f *filter) ability() *bind.Ability { return f.visibleFor }

func (f *filter) adjustment() bind.TableAdjustment {
	label := bind.MessageOf(f.labelKey)
	if label == nil && f.attribute != "" {
		label = i18n.AttributeLabel(f.attribute).Message
	}

	return bind.TableAdjustment{Part: bind.TableFilter, Label: label, Texts: f.texts.messages()}
}

func columnOf(own bool, column string) string {
	if !own {
		return ""
	}

	return column
}

func (f *filter) base(name, label string) schema.FilterBase {
	f.attribute = ""
	if f.label == "" {
		f.attribute = name
	}
	base := schema.FilterBase{Name: name, Label: label}
	if f.alwaysOn {
		base.AlwaysOn = new(true)
	}
	if f.promoted {
		base.Promoted = new(true)
	}

	return base
}

func defaultOf(value string) *schema.FilterValue {
	if value == "" {
		return nil
	}

	return &schema.FilterValue{Value: value}
}

// TernaryFilter keeps the records whose bool column is true or false, or
// whose nullable column holds a value or none, or those of a query of its
// own for each, with a third choice that keeps them all.
type TernaryFilter struct {
	filter

	shown schema.TernaryFilter
	query *bind.ValuedNarrowing[bool]
}

// NewTernaryFilter returns a filter of the column of field, a pointer to a
// field of the probe that the resource's table function receives: a bool
// column, which it keeps true or false, or a nullable one, which it keeps
// with a value or without:
//
//	table.NewTernaryFilter(&p.Featured)
func NewTernaryFilter[V any](field *V) *TernaryFilter {
	return &TernaryFilter{filter: newFieldFilter(field)}
}

// NewQueryTernaryFilter returns a filter named name, its key in
// ?filter[name]=, which keeps the records of the query that QueryFunc
// returns for yes or for no, such as the posts that readers answered:
//
//	table.NewQueryTernaryFilter("has_comments").QueryFunc(hasComments)
func NewQueryTernaryFilter(name string) *TernaryFilter {
	return &TernaryFilter{filter: newFilter(name)}
}

// QueryFunc sets the query of a filter that NewQueryTernaryFilter returns:
// what narrow returns from the list's query for the user and the choice,
// true for yes and false for no.
//
// Either choice keeps no record for a guest. The resource checks M and U
// against its own when the panel registers.
func (f *TernaryFilter) QueryFunc[M any, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U, value bool) (*model.Builder[M], error)) *TernaryFilter {
	f.query = bind.ValuedQueryOf(narrow)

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
	f.alwaysOn = true

	return f
}

// Promoted shows the filter as a button of its own beside the list's search,
// which applies as it changes. A table promotes at most three of its filters,
// whose layout opens the others behind the Filters button.
func (f *TernaryFilter) Promoted() *TernaryFilter {
	f.promoted = true

	return f
}

// VisibleFor shows the filter only to the users whom ability allows, a
// policy's function without a record, which the panel asks on each request.
// Any other user's list has no such filter, whatever its address says. It
// tidies the list: the policy and QueryFunc guard the records.
//
//	table.NewTernaryFilter(&p.Featured).VisibleFor(policies.ViewFee)
func (f *TernaryFilter) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *TernaryFilter {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

// Label sets the filter's label in place of the one its column's name gives.
func (f *TernaryFilter) Label[T i18n.Words](label T) *TernaryFilter {
	f.label, f.labelKey = messages.WordsOf(label)

	return f
}

// Placeholder sets the label of the choice that keeps every record.
func (f *TernaryFilter) Placeholder[T i18n.Words](placeholder T) *TernaryFilter {
	words, key := messages.WordsOf(placeholder)
	f.shown.Placeholder = &words
	f.texts.set("placeholder", key)

	return f
}

// TrueLabel sets the label of the choice that keeps the true records.
func (f *TernaryFilter) TrueLabel[T i18n.Words](label T) *TernaryFilter {
	words, key := messages.WordsOf(label)
	f.shown.TrueLabel = &words
	f.texts.set("trueLabel", key)

	return f
}

// FalseLabel sets the label of the choice that keeps the false records.
func (f *TernaryFilter) FalseLabel[T i18n.Words](label T) *TernaryFilter {
	words, key := messages.WordsOf(label)
	f.shown.FalseLabel = &words
	f.texts.set("falseLabel", key)

	return f
}

// Default keeps the records that are value while the query string sets none
// of the table's filters, as when the list first opens.
func (f *TernaryFilter) Default(value bool) *TernaryFilter {
	f.shown.Default = ternary(value)

	return f
}

func ternary(value bool) string {
	if value {
		return "1"
	}

	return "0"
}

func (f *TernaryFilter) schema(name, label string) (schema.Filter, error) {
	shown := f.shown
	shown.FilterBase = f.base(name, label)

	return schema.FilterOf(schema.BuiltinFilter{TernaryFilter: &shown})
}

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
	if f.query != nil {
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
	filter, err := f.schema(field.Column, label)
	bound := bind.Filter{
		Name:    field.Column,
		Column:  field.Column,
		Default: defaultOf(f.shown.Default),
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

func (f *TernaryFilter) bindQuery() (schema.Filter, bind.Filter, error) {
	label := cmp.Or(f.label, bind.Field{Column: f.name}.Label())
	filter, err := f.schema(f.name, label)
	narrow := f.query
	bound := bind.Filter{
		Name:         f.name,
		Default:      defaultOf(f.shown.Default),
		Callbacks:    narrow.Callbacks(),
		WithoutQuery: narrow == nil,
		Constrain: func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			keep, ok := choice(value)
			if !ok {
				return nil, nil
			}
			return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query rows.Rows) rows.Rows {
				return narrow.Apply(ctx, query, keep)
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

	shown        schema.SelectFilter
	optionKeys   messages.Labels
	loadOptions  func(ctx context.Context) ([]schema.SelectOption, error)
	optionsUser  reflect.Type
	relationship func(probe *bind.Probe) (relationshipFilter, error)
	narrowed     bind.Narrowed
	optionLabel  func(ctx context.Context, record any) string
	labelled     reflect.Type
}

type relationshipFilter struct {
	name, foreignKey, title string
	related                 reflect.Type
	records                 bind.Records
	// Set with QueryFunc: the subquery of the related records' keys for the request on ctx, none for a guest.
	offered func(ctx context.Context) *db.Query
}

// NewSelectFilter returns a filter of the column of field, a pointer to a
// field of the probe that the resource's table function receives, which
// offers the options that Options gives:
//
//	table.NewSelectFilter(&p.Status).Options(form.Option("draft", "Draft"))
func NewSelectFilter[V any](field *V) *SelectFilter {
	return &SelectFilter{filter: newFieldFilter(field)}
}

// NewRelationshipSelectFilter returns a filter of the records whose
// belongs-to relationship, a pointer to the probe's field of it, relates the
// chosen record, which it shows by title, a pointer to a column of it:
//
//	table.NewRelationshipSelectFilter(&p.Author, &p.Author.Name).Searchable()
func NewRelationshipSelectFilter[R, V any](relation **R, title *V) *SelectFilter {
	titleColumn, problem := bind.ColumnIn(*relation, title)
	f := &SelectFilter{filter: newFieldFilter(nil)}
	f.relationship = func(probe *bind.Probe) (relationshipFilter, error) {
		if problem != nil {
			return relationshipFilter{}, problem
		}
		found, err := probe.Relation(relation)
		if err != nil {
			return relationshipFilter{}, err
		}
		if found.Kind != "belongs_to" {
			return relationshipFilter{}, fmt.Errorf("the %s relationship's kind is %s, which a select filter can't keep yet: it keeps a belongs_to", found.Name, found.Kind)
		}
		choices := bind.Choices{Model: rows.ModelOf[R](), Title: titleColumn, Label: f.optionLabel}
		if err := f.narrowed.CheckRelated("the filter's", "the "+found.Name+" relationship's", found.Related); err != nil {
			return relationshipFilter{}, err
		}
		if f.narrowed.IsSet() {
			choices.Narrow = f.narrowed.Apply
		}
		if f.optionLabel != nil && f.labelled != found.Related {
			return relationshipFilter{}, fmt.Errorf("the filter's OptionLabelFunc labels records of %s, but the %s relationship's records are %s", f.labelled, found.Name, found.Related)
		}
		records, err := bind.NewRecords(choices)
		if err != nil {
			return relationshipFilter{}, err
		}
		filter := relationshipFilter{name: found.Name, foreignKey: found.ForeignKey, title: titleColumn, related: found.Related, records: records}
		if f.narrowed.IsSet() {
			filter.offered = func(ctx context.Context) *db.Query {
				return f.narrowed.Apply(ctx, choices.Model.Query()).Select(found.OwnerKey)
			}
		}

		return filter, nil
	}

	return f
}

// Scope keeps the related records that a relationship's filter offers to
// those that scope keeps, such as the writers among the staff. The filter
// keeps the records related to a chosen record among those alone:
//
//	table.NewRelationshipSelectFilter(&p.Author, &p.Author.Name).Scope(models.Writers)
func (f *SelectFilter) Scope[R any](scope func(query *model.Builder[R]) *model.Builder[R]) *SelectFilter {
	f.narrowed.Scope = bind.ScopeOf(scope)

	return f
}

// QueryFunc narrows the related records as Scope does, for the request on
// ctx and its user. A guest is offered none, and the filter keeps no record
// for one.
func (f *SelectFilter) QueryFunc[R, U any](narrow func(ctx context.Context, query *model.Builder[R], user *U) (*model.Builder[R], error)) *SelectFilter {
	f.narrowed.Query = bind.QueryOf(narrow)

	return f
}

// OptionLabelFunc labels each related record that a relationship's filter
// offers, and its chip, by label, in place of its title column.
func (f *SelectFilter) OptionLabelFunc[R any](label func(ctx context.Context, record *R) string) *SelectFilter {
	f.labelled = reflect.TypeFor[R]()
	f.optionLabel = func(ctx context.Context, record any) string { return label(ctx, rows.As[R](record)) }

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
	f.alwaysOn = true

	return f
}

// Promoted shows the filter as a button of its own beside the list's search,
// which applies as it changes. A table promotes at most three of its filters,
// whose layout opens the others behind the Filters button.
func (f *SelectFilter) Promoted() *SelectFilter {
	f.promoted = true

	return f
}

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *SelectFilter) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *SelectFilter {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

// Label sets the filter's label in place of the one its column's name gives.
func (f *SelectFilter) Label[T i18n.Words](label T) *SelectFilter {
	f.label, f.labelKey = messages.WordsOf(label)

	return f
}

// EnumOptions offers values, such as each constant of an enum type,
// labelled by their Label method, as form.Select's EnumOptions does:
//
//	table.NewSelectFilter(&p.Stage).EnumOptions(models.StageDraft, models.StagePublished)
func (f *SelectFilter) EnumOptions[E i18n.Labeled[T], T i18n.Words](values ...E) *SelectFilter {
	return f.Options(enumOptions[E, T](values)...)
}

func enumOptions[E i18n.Labeled[T], T i18n.Words](values []E) []form.SelectOption {
	options := make([]form.SelectOption, len(values))
	for i, value := range values {
		options[i] = form.Option(fmt.Sprint(value), value.Label())
	}

	return options
}

// shownOptions returns options as they read at boot, with
// their labels for each request to read in its language.
func shownOptions(options []form.SelectOption) ([]schema.SelectOption, messages.Labels) {
	var keys messages.Labels
	shown := make([]schema.SelectOption, len(options))
	for i, option := range options {
		shown[i] = keys.Option(option.Value, option.Label)
	}

	return shown, keys
}

// Options sets the options, in the order the filter shows them, as
// form.Option("draft", "Draft") gives each.
func (f *SelectFilter) Options(options ...form.SelectOption) *SelectFilter {
	f.shown.Options, f.optionKeys = shownOptions(options)

	return f
}

func (f *SelectFilter) adjustment() bind.TableAdjustment {
	adjustment := f.filter.adjustment()
	adjustment.Options = f.optionKeys.Messages()

	return adjustment
}

// OptionsFunc sets the options that options gives the list's user, in the
// order the filter shows them, each value one of the column's: what the
// server reads as each visit of the list asks, such as the distinct values
// that a plugin's table holds.
//
//	table.NewSelectFilter(&m.Collection).OptionsFunc(func(ctx context.Context, user *models.User) ([]schema.SelectOption, error) {
//		return collections(ctx)
//	})
//
// The list page loads them after the records, as a relationship's filter's
// related records, so the resource's schema, which every user with the same
// answer shares, holds none. A value outside them filters the list as any
// value of the column does, within what the list shows the user. The
// resource checks U against its own when the panel registers.
func (f *SelectFilter) OptionsFunc[U any](options func(ctx context.Context, user *U) ([]schema.SelectOption, error)) *SelectFilter {
	f.optionsUser = reflect.TypeFor[U]()
	f.loadOptions = func(ctx context.Context) ([]schema.SelectOption, error) { return options(ctx, auth.User[U](ctx)) }

	return f
}

// Placeholder sets the text of the filter's select while it keeps every
// record.
func (f *SelectFilter) Placeholder[T i18n.Words](placeholder T) *SelectFilter {
	words, key := messages.WordsOf(placeholder)
	f.shown.Placeholder = &words
	f.texts.set("placeholder", key)

	return f
}

// Multiple chooses several options, and keeps the records that hold one of
// them.
func (f *SelectFilter) Multiple() *SelectFilter {
	f.shown.Multiple = new(true)

	return f
}

// Searchable lets the user type to narrow the options.
func (f *SelectFilter) Searchable() *SelectFilter {
	f.shown.Searchable = new(true)

	return f
}

// Preload loads a relationship's first options with the list, rather than
// as the user types.
func (f *SelectFilter) Preload() *SelectFilter {
	f.shown.Preload = new(true)

	return f
}

// EmptyOption adds a choice that keeps the records without a value, such as
// the posts without an author, which the renderer labels "None" unless
// EmptyOptionLabel says otherwise.
func (f *SelectFilter) EmptyOption() *SelectFilter {
	f.shown.EmptyOption = new(true)

	return f
}

// EmptyOptionLabel sets the label of the choice that EmptyOption adds.
func (f *SelectFilter) EmptyOptionLabel[T i18n.Words](label T) *SelectFilter {
	words, key := messages.WordsOf(label)
	f.shown.EmptyOptionLabel = &words
	f.texts.set("emptyOptionLabel", key)

	return f
}

// Default keeps the records that hold value, an option's value, or for a
// multiple filter a slice of them, while the query string sets none of the
// table's filters. Each value is its text, as fmt.Sprint writes it and as
// EnumOptions writes an option's value.
func (f *SelectFilter) Default(value any) *SelectFilter {
	list := reflect.ValueOf(value)
	if list.Kind() != reflect.Slice && list.Kind() != reflect.Array {
		f.shown.Default = &schema.FilterValue{Value: fmt.Sprint(value)}

		return f
	}
	texts := make([]string, list.Len())
	for i := range texts {
		texts[i] = fmt.Sprint(list.Index(i).Interface())
	}
	f.shown.Default = &schema.FilterValue{Values: texts}

	return f
}

func (f *SelectFilter) bind(probe *bind.Probe) (schema.Filter, bind.Filter, error) {
	var problems []error
	shown := f.shown
	emptyOption := optional.Value(shown.EmptyOption)
	if optional.Value(shown.Multiple) && emptyOption {
		problems = append(problems, errors.New("a multiple select filter can't have an empty option"))
	}
	var name, label, column string
	var columnType reflect.Type
	var relation relationshipFilter
	if f.loadOptions != nil && (f.relationship != nil || len(shown.Options) > 0) {
		problems = append(problems, errors.New("a select filter's OptionsFunc gives its options, which Options or a relationship gives too: keep one"))
	}
	if f.relationship != nil {
		found, err := f.relationship(probe)
		if err != nil {
			return schema.Filter{}, bind.Filter{}, err
		}
		relation = found
		name, column = found.name, found.foreignKey
		shown.Relationship = &schema.FilterRelationship{Name: found.name, TitleAttribute: found.title}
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
		if len(shown.Options) == 0 && f.loadOptions == nil {
			problems = append(problems, fmt.Errorf("the %s select filter offers no option: call Options or OptionsFunc", name))
		}
	}
	shown.FilterBase = f.base(name, label)
	filter, err := schema.FilterOf(schema.BuiltinFilter{SelectFilter: &shown})
	problems = append(problems, err)
	options := make([]string, len(shown.Options))
	for i, option := range shown.Options {
		options[i] = option.Value
	}
	choices := options
	if emptyOption && f.loadOptions == nil {
		choices = append(slices.Clone(options), emptyChoice)
	}
	bound := bind.Filter{
		Choices:  choices,
		Name:     name,
		Column:   columnOf(f.relationship == nil, column),
		Default:  shown.Default,
		Preloads: f.relationship != nil && (!optional.Value(shown.Searchable) || optional.Value(shown.Preload)),
		Constrain: func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			if emptyOption && value.Value == emptyChoice {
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
	if f.loadOptions != nil {
		bound.LoadOptions, bound.LoadOptionsUser = f.loadOptions, f.optionsUser
	}
	if f.relationship != nil {
		bound.Tells = []string{relation.foreignKey, relation.name + "__" + relation.title}
		bound.Related = relation.related
		bound.Options = relation.records.Options
		bound.OptionLabels = relation.records.Labels
	}

	return filter, bound, errors.Join(problems...)
}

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
		// JSON has no NaN and no infinity, which the text may name.
		return number, err == nil && !math.IsNaN(number) && !math.IsInf(number, 0)
	case reflect.Bool:
		value, err := strconv.ParseBool(text)
		return value, err == nil
	}

	return text, true
}
