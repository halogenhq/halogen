package bind

import (
	"context"
	"encoding/json/jsontext"
	"reflect"
	"slices"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// Form is a resource's form once its fields are resolved: the schema it
// sends and the inputs it writes.
type Form struct {
	Schema schema.Form
	Inputs []Input
	// Adjustments are what the form's components change for each request.
	Adjustments []Adjustment
	// DisabledWhen, when set, locks the edit page's form while it holds over
	// the stored record: every field read-only, and none written.
	DisabledWhen *schema.Expr
	// Actions is the form's actions, beside its fields, in its sections and
	// among its components.
	Actions []FormAction
}

// Input is a form field that writes its column from the request's value
// under the column's name.
type Input struct {
	Field Field
	// Label is the field's label.
	Label string
	// Attribute is what the validation messages name the field by: its
	// ValidationAttribute, or else its label with a lower-case first letter.
	Attribute string
	// AttributeFunc, when set, gives Attribute for the request on ctx, as a
	// label from a catalog reads in the request's locale.
	AttributeFunc func(ctx context.Context) string
	// Clean, when set, is what the field makes of its submitted value before
	// it is validated, for the request on ctx, such as a text without the
	// whitespace at its ends.
	Clean func(ctx context.Context, value any) any
	// Rules are the field's validation rules, which run on the value that the
	// request sends for it.
	Rules []validation.Rule
	// Messages replace the messages of the field's failed rules, by the name
	// that Laravel gives the rule, such as unique.
	Messages map[string]string
	// RequiredOn lists the operations on which the field requires a value.
	RequiredOn []schema.Operation
	// HiddenOn lists the operations whose pages don't show the field.
	HiddenOn []schema.Operation
	// Unwritten lists the operations on which the field is hidden or
	// disabled, so that a request never writes it there, whatever value it
	// carries.
	Unwritten []schema.Operation
	// Conditions are the expressions over the form's values that hide,
	// disable or require the field, which the server evaluates on the
	// submitted values as the browser does.
	Conditions Conditions
	// Default is the value that the create page starts with, as JSON, which
	// a create also writes when the request leaves the field out, if any.
	Default jsontext.Value
	// DefaultFunc, when set, computes the default for the request on ctx, as
	// JSON, in place of Default.
	DefaultFunc func(ctx context.Context) (jsontext.Value, error)
	// Unique is whether no other record of the model may hold the value,
	// which the resource checks against its table, leaving out the record
	// that it updates.
	Unique bool
	// UniqueWhere, when set, narrows the rows that the unique rule checks:
	// a func(*model.Builder[M]) *model.Builder[M] over the resource's model
	// M, which the resource checks when it boots.
	UniqueWhere any
	// VisibleFor and EditableFor, when set, report whether the user on ctx
	// may see the field and change it, by a policy's ability.
	VisibleFor  func(ctx context.Context) (bool, error)
	EditableFor func(ctx context.Context) (bool, error)
	// FillOnCreate, when set, gives the value that a create writes, whatever
	// the request sends, for the user on ctx.
	FillOnCreate func(ctx context.Context) (any, error)
	// Related is the model whose records a relationship select chooses, or
	// nil.
	Related reflect.Type
	// Exists is a relationship select's rule that its value is a record of
	// the related model, which the resource checks when the panel has no
	// resource of that model, whose scope it checks otherwise.
	Exists validation.Rule
	// Options, when set, finds the options of a select that loads them from
	// the field-options endpoint.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// NarrowsFor is the user type that a relationship select's function
	// over the related model's query takes, which the resource checks when
	// it boots.
	NarrowsFor reflect.Type
	// Holds, for a relationship select that narrows its options, reports
	// whether each of keys is a record of base, the related resource's
	// scope or nil, that the select's function keeps for the user on ctx.
	Holds func(ctx context.Context, base any, keys []any) (bool, error)
	// Parents are the columns of the fields whose values a select's options
	// follow, in order, which a write checks its choice against.
	Parents []string
	// StateUpdated, when set, runs the field's AfterStateUpdated over the
	// form's state on operation's page, the values by column, and returns
	// what it changed.
	StateUpdated func(ctx context.Context, operation schema.Operation, values map[string]jsontext.Value) (schema.FormStatePatch, error)
	// OptionLabels, when set, finds the labels of the options that a
	// record's value chooses, which the edit and view pages preload.
	OptionLabels func(ctx context.Context, values []string) ([]schema.SelectOption, error)
	// Wire, when set, is the type that the request's value binds to in
	// place of the column's, such as the list of tags that a text column
	// stores joined.
	Wire reflect.Type
	// Dehydrate, when set, sets column, the field of the record, from wire,
	// the request's value bound to Wire.
	Dehydrate func(wire, column reflect.Value) error
	// Format, when set, turns the column's value, as the record's JSON
	// writes it, into the value that the form starts with.
	Format func(stored jsontext.Value) (jsontext.Value, error)
	// Link, when set, makes the field write a belongs-to-many relationship's
	// join rows in place of a column.
	Link *Link
	// TreeNode, when set, makes a tree select of the form's own model leave
	// the record being edited out: it reads the record whose key is key, as
	// [TreeNode] returns it, so that a save refuses a parent that is the
	// record or sits under it.
	TreeNode func(ctx context.Context, key any) (parent any, found bool, err error)
	// CurrentPassword is whether the field takes the user's current
	// password, which a write checks against their hash once the input is
	// valid.
	CurrentPassword bool
	// Upload, when set, makes the field a file field: its value is the
	// paths of stored files and the tokens of uploads, which a write stores.
	Upload *files.Upload
}

// Link is a belongs-to-many relationship whose related records a field
// chooses by their keys, which the request sends as text.
type Link struct {
	// Relation is the relationship's name, which the record loads and syncs.
	Relation string
	// Keys converts the keys that the request sends to the related model's
	// key type.
	Keys func(keys []string) ([]any, error)
}

// WireType returns the type that the request's value binds to.
func (i Input) WireType() reflect.Type {
	if i.Wire != nil {
		return i.Wire
	}

	return i.Field.Type
}

// Writes reports whether the input writes its column on operation.
func (i Input) Writes(operation schema.Operation) bool {
	return !slices.Contains(i.Unwritten, operation)
}

// RulesOn returns the input's validation rules on operation, starting with
// the required rule when the field requires a value there, or when required,
// because its RequiredWhen holds.
func (i Input) RulesOn(operation schema.Operation, required bool) []validation.Rule {
	if required || slices.Contains(i.RequiredOn, operation) {
		return append([]validation.Rule{rule.Required}, i.Rules...)
	}

	return i.Rules
}

// Table is a resource's table once its columns are resolved: the schema it
// sends and what its query string may ask of the list.
type Table struct {
	Schema schema.Table
	// Model is the model whose records the table lists.
	Model reflect.Type
	// Sortable are the columns that ?sort= may name.
	Sortable []string
	// Searchable are the model's columns that ?search= looks in.
	Searchable []string
	// SearchRelated are the related records' columns that ?search= looks in.
	SearchRelated []RelatedColumn
	// PageSizes are the page sizes that ?per_page= may ask for, the first
	// being the default.
	PageSizes []int
	// Filters are the filters that ?filter[name]= sets.
	Filters []Filter
	// Cursor is whether the list pages by cursor, ?cursor=, rather than by
	// page number.
	Cursor bool
	// Simple is whether the list pages by number without counting its
	// records.
	Simple bool
	// Counts are the columns that count each record's related records, by
	// their names, each with the relationship that it counts, which the list
	// loads and sorts by.
	Counts map[string]string
	// Aggregates are the columns that aggregate each record's related
	// records other than by counting them, which the list loads.
	Aggregates []Aggregate
	// Related are the columns of the record that a belongs-to relationship
	// relates to each record, by their names, which the list loads, and
	// sorts by when they are sortable.
	Related map[string]RelatedColumn
	// Computed are the columns whose values a function computes from each
	// record.
	Computed []Computed
	// SortBy are the model's columns that a computed column sorts by, by
	// its name.
	SortBy map[string][]string
	// Tabs are the tabs that ?tab= chooses, the first being the default.
	Tabs []Tab
	// Adjustments are what the table's columns, filters and tabs change for
	// each request.
	Adjustments []TableAdjustment
	// Images are the image columns that read their images' paths from a
	// disk, whose URLs the list sends in their place.
	Images []ImageColumn
}

// ImageColumn is an image column whose values are paths on Storage.
type ImageColumn struct {
	Name    string
	Storage files.Storage
}

// Aggregate is a column that aggregates the records that a relationship
// relates to each record: Fn, exists, sum or avg, of the related model's
// Column, which sum and avg name.
type Aggregate struct {
	Fn, Relation, Column string
}

// Computed is a column whose value State computes from each record, a
// pointer to the model's struct.
type Computed struct {
	Name  string
	State func(record any) any
}

// Relations returns the relationships whose related records the list loads
// for its columns.
func (t *Table) Relations() []string {
	var relations []string
	for _, column := range t.Related {
		if !slices.Contains(relations, column.Relation) {
			relations = append(relations, column.Relation)
		}
	}
	slices.Sort(relations)

	return relations
}
