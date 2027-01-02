package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"iter"
	"maps"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/broadcast"
	"go.laravel.com/db"
	"go.laravel.com/pagination"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// Form is a resource's form once its fields are resolved: the schema it
// sends and the inputs it writes.
type Form struct {
	Schema schema.Form
	// HasColumns says that the form sets its own columns.
	HasColumns bool
	Inputs     []Input
	// Adjustments are what the form's components change for each request.
	Adjustments []Adjustment
	// DisabledWhen, when set, locks the edit page's form while it holds over
	// the stored record: every field read-only, and none written.
	DisabledWhen *schema.Expr
	// Actions is the form's actions, beside its fields, in its sections and
	// among its components.
	Actions []FormAction
	// Entries is the form's entries, which show the record beside its
	// fields.
	Entries []Entry
	// SaveButtons are the buttons beside the form's own save.
	SaveButtons []SaveButton
	// StepHooks are the AfterValidation of its wizard's steps.
	StepHooks []StepHook
}

// Icons is what an icon picker offers: Only's icons, or without them every
// icon of the panel's sets and Lucide.
type Icons struct {
	Only []schema.Icon
}

// OneColumn lays the form out in one column, as a guest page's card does,
// unless it sets its own.
func (f *Form) OneColumn() {
	if !f.HasColumns {
		f.Schema.Columns = grid.Columns(1)
	}
}

// FieldsOf returns every field of inputs by its path after prefix, a list's
// items' after the list's own.
func FieldsOf(inputs []Input, prefix string) iter.Seq2[string, Input] {
	return func(yield func(string, Input) bool) {
		for _, input := range inputs {
			path := prefix + input.Field.Column
			if !yield(path, input) {
				return
			}
			if input.Items == nil {
				continue
			}
			for _, kind := range input.Items.Kinds {
				child := path + "."
				if kind.Block != "" {
					child += kind.Block + "."
				}
				for name, field := range FieldsOf(kind.Inputs, child) {
					if !yield(name, field) {
						return
					}
				}
			}
		}
	}
}

// Find returns the field at path among inputs, such as cover, a repeater
// item's speakers.headshot or a builder block's sections.sponsor.logo, and
// the field of inputs that holds it, which is itself at a path of one column.
// It chooses between two that share a column as [InputAt] does.
func Find(inputs []Input, path string, prefers ...func(Input) bool) (owner, field Input, found bool) {
	head, rest, nested := strings.Cut(path, ".")
	owner, found = InputAt(inputs, head, prefers...)
	field = owner
	for found && nested {
		if field.Items == nil {
			return owner, field, false
		}
		block := ""
		if field.Items.Blocks {
			if block, rest, nested = strings.Cut(rest, "."); !nested {
				return owner, field, false
			}
		}
		kind, ok := field.Items.Kind(block)
		if !ok {
			return owner, field, false
		}
		head, rest, nested = strings.Cut(rest, ".")
		field, found = InputAt(kind.Inputs, head, prefers...)
	}

	return owner, field, found
}

// InputAt returns the field of inputs whose column is column. Of two that
// share it, it returns the one that prefers hold for, the first of them
// before the next.
func InputAt(inputs []Input, column string, prefers ...func(Input) bool) (Input, bool) {
	var on []Input
	for _, input := range inputs {
		if input.Field.Column == column {
			on = append(on, input)
		}
	}
	if len(on) == 0 {
		return Input{}, false
	}
	for _, prefer := range prefers {
		if of := slices.DeleteFunc(slices.Clone(on), func(input Input) bool { return !prefer(input) }); len(of) > 0 {
			on = of
		}
	}

	return on[0], true
}

// Input is a form field that writes its column from the request's value
// under the column's name.
type Input struct {
	// Site is where the host declares the field.
	Site  callsite.Site
	Field Field
	// Choice is whether the field chooses among options, whose values are text.
	Choice bool
	// Label is the field's label, and LabelKey reads it in each
	// request's language.
	Label    string
	LabelKey *i18n.Label
	// Attribute is what the validation messages name the field by: its
	// ValidationAttribute, or else its label with a lower-case first letter.
	Attribute string
	// AttributeFunc, when set, gives Attribute in the language of the
	// request on ctx.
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
	Messages map[string]i18n.Label
	// RequiredOn lists the operations on which the field requires a value.
	RequiredOn []schema.Operation
	// NeedsValue is whether the column can't be empty, so that a write that
	// sends null for it fails.
	NeedsValue bool
	// HiddenOn lists the operations whose pages don't show the field.
	HiddenOn []schema.Operation
	// Hidden is whether no page shows the field, a form.Hidden.
	Hidden bool
	// Unwritten lists the operations on which the field is hidden or
	// disabled, so that a request never writes it there, whatever value it
	// carries.
	Unwritten []schema.Operation
	// ReadOnlyOn lists the operations on which the field is read-only and not
	// disabled, so that the page shows what a hook sets in it.
	ReadOnlyOn []schema.Operation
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
	// UniqueWhere, when set, narrows the rows that the unique rule checks, a
	// query of UniqueIn, which the resource checks when it boots.
	UniqueWhere func(query rows.Rows) rows.Rows
	UniqueIn    reflect.Type
	// AnyLength is whether the field takes a text whose length nothing limits.
	AnyLength bool
	// VisibleFor and EditableFor, when set, decide who sees the field and who
	// changes it.
	VisibleFor  *Ability
	EditableFor *Ability
	// FillOnCreate, when set, gives the value that a create writes, whatever
	// the request sends, for the user on ctx.
	FillOnCreate func(ctx context.Context) (any, error)
	// Related is the model whose records a relationship select chooses, or
	// nil.
	Related reflect.Type
	// Codes are the codes of a standard that the field chooses from, or nil.
	Codes *codes.Options
	// Describes says what the value is, for a program that fills in the field,
	// where its type doesn't, or is empty.
	Describes string
	// JoinRow is whether the field holds a relation manager's join row,
	// whose fields Items gives, beside the related record's own.
	JoinRow bool
	// JoinRows, when set, is the belongs-to-many relationship whose links
	// the field's items are, each a related record's key and its join row's
	// values, which Items' fields give.
	JoinRows *JoinRows
	// Whole is whether the field's value fails as one, as a key-value
	// field's pairs do: a failure of a part of it, such as details.0.1, is
	// the field's, which the page shows.
	Whole bool
	// Translatable is whether the field keeps a value for each of the
	// panel's content locales, in a JSON column that maps each locale to its
	// value: Rules apply to each locale's value, under the field's column and
	// the locale, as title.vi.
	Translatable bool
	// RequiredLocales are the content locales in which a translatable field
	// that the operation requires needs a value, or none for the panel's
	// first.
	RequiredLocales []string
	// Exists is a relationship select's rule that its value is a record of
	// the related model, which a write outside a panel checks, where no
	// resource of that model bounds the records with its scope.
	Exists validation.Rule
	// Options, when set, finds the options of a select that loads them from
	// the field-options endpoint.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// OptionsPage, for the records of a relationship, finds a page of them.
	OptionsPage func(ctx context.Context, query OptionsQuery, page pagination.Page) (*pagination.Paginator[schema.SelectOption], error)
	// NarrowsFor is the user type that a relationship select's function
	// over the related model's query takes, which the form's resource, page
	// or dashboard checks when it boots.
	NarrowsFor reflect.Type
	// Holds, for a relationship select that narrows its options, reports
	// whether each of keys is a record of base, the related resource's
	// scope or nil, that the select's function keeps for the user on ctx.
	Holds func(ctx context.Context, base rows.Rows, keys []any) (bool, error)
	// Parents are the columns of the fields whose values a select's options
	// follow, in order, which a write checks its choice against.
	Parents []string
	// StateUpdated, when set, runs the field's AfterStateUpdated over the
	// form's state and returns what it changed.
	StateUpdated func(ctx context.Context, state FormState) (schema.FormStatePatch, error)
	// OptionLabels, when set, finds the labels of the options that a
	// record's value chooses, which the edit and view pages preload. A
	// relationship's are of the records of base, the related model's query
	// that the user on ctx reaches, and any other select ignores base.
	OptionLabels func(ctx context.Context, base rows.Rows, values []string) ([]schema.SelectOption, error)
	// Icons, when set, makes the field an icon picker, whose icons the
	// field-options endpoint finds.
	Icons *Icons
	// SearchResults is whether a select's Options are what the server finds
	// as the user types, of no relationship, whose OptionLabels a write's
	// chosen values must be among.
	SearchResults bool
	// Tags, when set, are what a tags input suggests, beside the tags that
	// its Options find, and who adds others.
	Tags *Tags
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
	// Canonical, when set, gives one text to the values of the column that
	// engines write differently, such as a time with its fractional seconds.
	Canonical func(stored jsontext.Value) (jsontext.Value, error)
	// Link, when set, makes the field write a belongs-to-many relationship's
	// join rows in place of a column.
	Link *Link
	// RelatedValue, when set, makes the field load and write a plugin's
	// related value, in rows of the plugin's own, in place of a column.
	RelatedValue RelatedValue
	// RecordOptions, when set, gives the options of a related value's
	// checkbox list for record, a pointer to the model that the page shows or
	// nil on create, to the user and in the locale of ctx, which the
	// field-options endpoint answers and a save's value keeps to.
	RecordOptions func(ctx context.Context, record any) (schema.CheckboxListOptions, error)
	// RelatedUploads, when set, lets a related value's field, or a custom
	// field of an action's modal, take files through the panel's upload
	// route, each checked by these rules. Its value holds their tokens, which
	// the related value takes as it saves, or the action as it runs.
	RelatedUploads *files.Rules
	// Tree, when set, makes a tree select of the form's own model leave the
	// record being edited out, so that a save refuses a parent that is the
	// record or sits under it.
	Tree *Tree
	// IgnoresRecord is whether a select of the form's own model leaves the
	// record being edited out, so that a save refuses it.
	IgnoresRecord bool
	// Password is whether the field masks a password, which a schema page
	// never shows from the data that its mount gives.
	Password bool
	// CurrentPassword is whether the field takes the user's current
	// password, which a write checks against their hash once the input is
	// valid.
	CurrentPassword bool
	// Upload, when set, makes the field a file field: its value is the
	// paths of stored files and the tokens of uploads, which a write stores,
	// or with Content, the content whose attached images they are.
	Upload *files.Upload
	// Morph, when set, makes the field the key of a polymorphic
	// relationship, whose records [Input.OfMorph] offers by the type that
	// another field holds.
	Morph *Morph
	// Modals are the modals that a relationship select offers, which the
	// panel grants each user as the related resource allows.
	Modals SelectModals
	// Records, for a relationship select that offers its table, find the
	// records that the table lists.
	Records *Records
	// CreateForm, when set, is the form of the related model that the create
	// option form shows and saves, in place of the related resource's.
	CreateForm *Form
	// Items, when set, makes the field a list of items, a repeater's or a
	// builder's, each of which the write validates with its own form.
	Items *Items
	// Children, when set, makes the items a has-many relationship's related
	// records, which a save writes in place of a column.
	Children *Children
	// Distinct is whether no two items of the list that holds the field may
	// hold the same value.
	Distinct bool
	// Day is whether the field shows the day alone of the moment that its
	// column holds.
	Day bool
	// Content is an editor's format, and a rich editor's rules, blocks and
	// mentions.
	Content *Content
}

// JoinRows is a belongs-to-many relationship whose join rows a repeater's
// items edit.
type JoinRows struct {
	// Relation is the relationship, with its join table and its columns.
	Relation Relation
	// Key is the item's field of the related record's key, the related
	// model's key column.
	Key string
	// Item is the type of an item: the related record's key beside the join
	// row's columns.
	Item reflect.Type
}

// Link is a belongs-to-many relationship whose related records a field
// chooses by their keys, which the request sends as text.
type Link struct {
	// Relation is the relationship's name, which the record loads and syncs.
	Relation string
	// Keys converts the keys that the request sends to the related model's
	// key type.
	Keys func(keys []string) ([]any, error)
	// Pivot holds the columns that a write sets in the join row of each
	// record that it links, nil for none.
	Pivot db.Values
	// MaxItems is how many keys the field takes before any rule reads them.
	MaxItems int
}

// Morph is a polymorphic relationship, whose key one field writes beside the
// field that writes its type.
type Morph struct {
	// Kind is the column of the type, which holds a model's morph name.
	Kind Field
	// Types are the models whose records the key may be of, in order.
	Types []MorphType
}

// MorphType is a model that a polymorphic relationship may hold a record of.
type MorphType struct {
	// Name is the model's morph name.
	Name string
	// Related is the model.
	Related reflect.Type
	// Records finds its records.
	Records Records
	// NarrowsFor is the user type that its function over the model's query
	// takes, if any.
	NarrowsFor reflect.Type
	// Modals are the modals that the record select opens while the type is
	// chosen.
	Modals SelectModals
}

// OfMorph returns the key of a polymorphic relationship as a relationship
// select of the model whose morph name is name. It returns any other field,
// or the key of a type that the field doesn't offer, which chooses nothing,
// as it is.
func (i Input) OfMorph(name string) Input {
	if i.Morph == nil {
		return i
	}
	for _, of := range i.Morph.Types {
		if of.Name == name {
			i.Related, i.OptionLabels = of.Related, of.Records.Labels
			i.Options, i.OptionsPage = of.Records.Options, of.Records.Page
			i.Holds, i.NarrowsFor, i.Morph, i.Modals = of.Records.Holds, of.NarrowsFor, nil, of.Modals
			i.Records = &of.Records
			return i
		}
	}

	return i
}

// Selects returns the relationship selects that the field is: itself, or the
// key of a polymorphic relationship as one for each of its types.
func (i Input) Selects() []Input {
	if i.Morph != nil {
		selects := make([]Input, len(i.Morph.Types))
		for at, of := range i.Morph.Types {
			selects[at] = i.OfMorph(of.Name)
		}
		return selects
	}
	if i.Related == nil {
		return nil
	}

	return []Input{i}
}

// UploadRules returns the checks of each file that the field takes through
// the panel's upload route, a file field's, a related value's or a custom
// field's, or false for a field that takes none.
func (i Input) UploadRules() (files.Rules, bool) {
	switch {
	case i.Upload != nil:
		return i.Upload.Rules, true
	case i.RelatedUploads != nil:
		return *i.RelatedUploads, true
	}

	return files.Rules{}, false
}

// WireType returns the type that the request's value binds to.
func (i Input) WireType() reflect.Type {
	if i.Wire != nil {
		return i.Wire
	}

	return i.Field.Type
}

// ShownOn returns whether operation's page shows a field, by which [Find]
// chooses between two of one column.
func ShownOn(operation schema.Operation) func(Input) bool {
	return func(input Input) bool { return !slices.Contains(input.HiddenOn, operation) }
}

// On returns the fields of inputs that operation's page shows, with those of
// each list's items.
func On(inputs []Input, operation schema.Operation) []Input {
	shown := slices.DeleteFunc(slices.Clone(inputs), func(input Input) bool { return !ShownOn(operation)(input) })
	for i, input := range shown {
		if input.Items == nil {
			continue
		}
		items := *input.Items
		items.Kinds = slices.Clone(items.Kinds)
		for at, kind := range items.Kinds {
			items.Kinds[at].Inputs = On(kind.Inputs, operation)
		}
		shown[i].Items = &items
	}

	return shown
}

// OfPage returns inputs, and those of each list's items, with one for each
// column: of two that share it, the one that operation's page shows.
func OfPage(inputs []Input, operation schema.Operation) []Input {
	var chosen []Input
	for _, input := range inputs {
		if slices.ContainsFunc(chosen, func(other Input) bool { return other.Field.Column == input.Field.Column }) {
			continue
		}
		input, _ = InputAt(inputs, input.Field.Column, ShownOn(operation))
		if input.Items != nil {
			items := *input.Items
			items.Kinds = slices.Clone(items.Kinds)
			for at, kind := range items.Kinds {
				items.Kinds[at].Inputs = OfPage(kind.Inputs, operation)
			}
			input.Items = &items
		}
		chosen = append(chosen, input)
	}

	return chosen
}

// Writes reports whether the input writes its column on operation.
func (i Input) Writes(operation schema.Operation) bool {
	return !slices.Contains(i.Unwritten, operation)
}

// Dehydrates reports whether a write takes sent, the request's value of the
// field. A blank password is left out, so the record keeps its own.
func (i Input) Dehydrates(sent any) bool {
	if !i.Password {
		return true
	}
	text, ok := sent.(string)

	return sent != nil && (!ok || strings.TrimSpace(text) != "")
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
	WholeSearch bool
	Schema      schema.Table
	// Model is the model whose records the table lists.
	Model reflect.Type
	// Sortable are the columns that ?sort= may name.
	Sortable []string
	// Searchable are the model's columns that ?search= looks in.
	Searchable []string
	// SearchRelated are the related records' columns that ?search= looks in.
	SearchRelated []RelatedColumn
	// UnshownSearch are the names of what ?search= looks in that no column
	// shows, a model's column or a related record's, which SearchNames
	// labels in a request's locale.
	UnshownSearch []string
	// PageSizes are the page sizes that ?per_page= may ask for, the first
	// being the default.
	PageSizes []int
	// Filters are the filters that ?filter[name]= sets.
	Filters []Filter
	// Groups are the groups that ?group= opens.
	Groups []Group
	// Expansion is what a row expands to, or nil for rows that don't.
	Expansion *Infolist
	// Cursor is whether the list pages by cursor, ?cursor=, rather than by
	// page number.
	Cursor bool
	// Simple is whether the list pages by number without counting its
	// records.
	Simple bool
	// CountLimit is the most records that the list counts, or 0 for all.
	CountLimit int
	// SearchMode is how ?search= matches the searchable columns, as
	// Contains does when empty.
	SearchMode schema.SearchMode
	// SearchLanguage is PostgreSQL's text search configuration of a
	// full-text search, or "" for english.
	SearchLanguage string
	// SearchVector is whether a full-text search on PostgreSQL reads the
	// table's search_vector column.
	SearchVector bool
	// FullText are the searchable text columns that the search folds, which
	// the model's full-text index covers, as a user who sees every column
	// searches them.
	FullText []string
	// EngineText are the fields of the index of the model's search engine
	// that an engine's search matches, by column.
	EngineText []string
	// The table's columns that search each of Searchable, "" for the table's
	// own search.
	searchedBy map[string][]string
	// Individual are the columns that search on their own,
	// ?search_columns[name]=, by name, each with what its search looks in.
	Individual map[string]Searched
	// Counts are the columns that count each record's related records, by
	// their names, each with the relationship that it counts, which the list
	// loads and sorts by.
	Counts map[string]string
	// Aggregates are the calculations loaded with the list, including counts.
	Aggregates []Aggregate
	// Trends are what the list's sparkline columns draw of related records.
	Trends []Trend
	// Related are the columns of the record that a belongs-to relationship
	// relates to each record, by their names, which the list loads, and
	// sorts by when they are sortable.
	Related map[string]RelatedColumn
	// RelatedTypes are the Go types of the values of the columns that show
	// related records' own, by their names: a slice's for a relationship to
	// several records.
	RelatedTypes map[string]reflect.Type
	// Of the related records that the list shows, as Showing sets it.
	shownRows func(column RelatedColumn) *db.Query
	// Computed are the columns whose values a function computes from each
	// record.
	Computed []Computed
	// Labels, when set, are the words that a relation manager's table names
	// its records with.
	Labels *TableLabels
	// JoinRows are a relation manager's columns of the join row that links
	// each record to the manager's owner, which the manager reads for each
	// page.
	JoinRows []JoinRowColumn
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
	// Translatable are the columns that show a translatable column's value
	// in the request's content locale, which a sort orders by and a search
	// looks in with the driver's fallback.
	Translatable []string
	// Exact are the searched columns whose search matches their exact text,
	// telling case and accents apart: those that WithoutSearchFolding sets,
	// and those that aren't text.
	Exact []string
	// Nullable are the model's columns that may hold NULL, its pointer
	// fields, whose sorts order the records without a value apart.
	Nullable []string
	// Text are the model's columns of text, whose sorts compare them in a
	// collation.
	Text []string
	// Enums are those of Text whose type is the application's own, such as
	// a status, whose sorts compare the values as the database stores them.
	Enums []string
	// NullsFirst are the columns whose sorts put the records without a
	// value first.
	NullsFirst []string
	// Binary are the columns whose sorts order their text by code point.
	Binary []string
	// Render are what the columns that render their text, such as from
	// Markdown, make of a record's text, by column.
	Render map[string]func(text string) string
	// Cells are the columns whose functions give each record's cell its
	// state, which the row carries under schema.CellStates.
	Cells []Cell
	// Currencies give the currency of each record's amount, by column, which an
	// export writes after it.
	Currencies map[string]func(record any) string
	// Maximums are what fills the bars of the progress columns whose maximum
	// is each record's own, which the row carries under schema.MaxValues.
	Maximums []*Maximum
	// RelatedLinks are the columns whose cells link to the record that their
	// relationship relates to each record.
	RelatedLinks []RelatedLink
	// RelatedPeeks are the columns whose cells peek at the record that their
	// relationship relates to each record.
	RelatedPeeks []RelatedPeek
	// ClickActions are the record actions that a click on a column's cell
	// runs, which the resource checks it offers.
	ClickActions []ClickAction
	// RecordColor, when set, gives each record the color that tints its
	// row, which the row carries under schema.RecordColor, or "" for none.
	RecordColor func(record any) schema.Color
	// RecordColorModel is the model whose records RecordColor reads.
	RecordColorModel reflect.Type
	// RecordURL, when set, gives each record the URL that its row links to
	// in place of the record's page, or "" for a row that isn't a link.
	RecordURL func(ctx context.Context, record any) (string, error)
	// ReadOnlyFor, when set, is the ability that makes the table read-only
	// for the user on ctx: it offers them no action and no selection, and
	// the panel refuses their runs of its actions.
	ReadOnlyFor *Ability
	// EmptyStateActions are the types of the list page's header actions
	// that an empty list offers, which the resource names at boot.
	EmptyStateActions []reflect.Type
	// SearchQuery, when set, narrows the list's query to what ?search=
	// finds, in place of the searchable columns, for the request on ctx, and
	// its Callback the model and the user that it takes.
	SearchQuery *ValuedNarrowing[string]
	// NamedSorts order the list by the name that ?sort= or the default sort
	// names, through their functions over its query.
	NamedSorts map[string]NamedSort
	// Editable are the columns whose cells write their column, by name.
	Editable map[string]Editable
	// Board, when set, lays the list out in columns by the value of one of its columns.
	Board *Board
	// Calendar, when set, lays the list out on the days of a calendar.
	Calendar *Calendar
	// Reorder, when set, is the column that keeps the order that the user
	// puts the records in.
	Reorder *Reorder
	// Tree, when set, is how the records show under one another.
	Tree *Tree
	// Summaries is what the list computes of each column's values that
	// summarizes them, by column name.
	Summaries map[string][]Summary
	// VisibleFor are the abilities of the columns that show only to some
	// users, by name.
	VisibleFor map[string]*Ability
	// What the filters' and the tabs' own VisibleFor left out of the table for its user, by name.
	refusedFilters, refusedTabs []string
	// LiveEvents are the host's broadcast events that refresh the list
	// beside the panel's own writes.
	LiveEvents []LiveEvent
}

// LiveEvent is a host's broadcast event that refreshes a list, on the
// private channel that the host broadcasts it on, whose {tenant} segment is
// the list's tenant's in a panel with tenants.
type LiveEvent struct {
	Channel string
	// Event is a zero value of the event, which names it.
	Event broadcast.Event
}

// LocaleFilters returns the names of the filters whose options are the
// panel's content locales.
func (t *Table) LocaleFilters() []string {
	var names []string
	for _, filter := range t.Filters {
		if filter.Locales {
			names = append(names, filter.Name)
		}
	}

	return names
}

// SearchIn makes the table's search look in the model's column for the
// table's column named by, or for the table itself when by is "".
func (t *Table) SearchIn(column, by string) {
	if !slices.Contains(t.Searchable, column) {
		t.Searchable = append(t.Searchable, column)
	}
	if t.searchedBy == nil {
		t.searchedBy = map[string][]string{}
	}
	t.searchedBy[column] = append(t.searchedBy[column], by)
}

// Searched returns the columns that the table's search looks in, and how it
// matches them. A full-text search whose index covers a column withheld
// from the user matches as Contains does, since MySQL and MariaDB read an
// index only over all the columns that it covers, and a match in the
// withheld column would tell its value.
func (t *Table) Searched() Searched {
	searched := Searched{Whole: t.WholeSearch, Columns: t.Searchable, Exact: t.Exact, Related: t.SearchRelated, Translatable: t.Translatable, Mode: t.SearchMode, Language: t.SearchLanguage, Vector: t.SearchVector, Table: TableOf(t.Model)}
	searched.Key, _ = KeyColumn(t.Model)
	if t.SearchMode == schema.SearchModeFullText {
		if slices.ContainsFunc(t.FullText, func(column string) bool { return !slices.Contains(t.Searchable, column) }) {
			searched.Mode = schema.SearchModeContains
		} else {
			searched.FullText = t.FullText
		}
	}

	return searched
}

// Showing returns t with every relationship of the list kept to the rows of
// its related table that rows returns, nil for all of them.
func (t *Table) Showing(ctx context.Context, rows func(column RelatedColumn) *db.Query) *Table {
	shown := *t
	shown.shownRows = rows
	shown.SearchRelated = shown.Shown(ctx, t.SearchRelated)
	shown.Individual = maps.Clone(t.Individual)
	for name, searched := range shown.Individual {
		searched.Related = shown.Shown(ctx, searched.Related)
		shown.Individual[name] = searched
	}
	shown.Related = maps.Clone(t.Related)
	for name, column := range shown.Related {
		shown.Related[name] = shown.Shown(ctx, []RelatedColumn{column})[0]
	}
	shown.Groups = slices.Clone(t.Groups)
	for i, group := range shown.Groups {
		if group.Related != nil {
			shown.Groups[i].Related = &shown.Shown(ctx, []RelatedColumn{*group.Related})[0]
		}
	}

	return &shown
}

// ShowsTranslations reports whether a column shows its text in the request's
// content locale: a translatable one, or one of a related record's column that
// the panel's driver on ctx translates.
func (t *Table) ShowsTranslations(ctx context.Context) bool {
	if len(t.Translatable) > 0 {
		return true
	}
	for _, column := range t.Related {
		if translatesColumn(ctx, column.Model, column.Column) {
			return true
		}
	}

	return false
}

// Shown returns columns kept to the related records that the list shows,
// each with whether the panel's driver on ctx translates it.
func (t *Table) Shown(ctx context.Context, columns []RelatedColumn) []RelatedColumn {
	columns = slices.Clone(columns)
	for i, column := range columns {
		if t.shownRows != nil {
			columns[i].Rows = t.shownRows(column)
		}
		columns[i].Translated = translatesColumn(ctx, column.Model, column.Column)
	}

	return columns
}

// constraintsShown returns constraints with those on a relationship kept to the related records that the list shows.
func (t *Table) constraintsShown(constraints []Constraint) []Constraint {
	constraints = slices.Clone(constraints)
	for i, constraint := range constraints {
		if constraint.Related != nil {
			constraints[i].Related = nil
			if related := *constraint.Related; t.shownRows != nil {
				if related.Rows = t.shownRows(related); related.Rows != nil {
					constraints[i].Related = &related
				}
			}
		}
		constraints[i].Groups = slices.Clone(constraint.Groups)
		for at, group := range constraint.Groups {
			constraints[i].Groups[at] = t.constraintsShown(group)
		}
	}

	return constraints
}

// Trigrams returns the columns that the table's search finds through a trigram
// index of each, which a search of the same records from elsewhere may read.
func (t *Table) Trigrams() []string {
	if t.SearchMode != schema.SearchModeTrigram {
		return nil
	}

	return slices.DeleteFunc(slices.Clone(t.Searchable), func(column string) bool {
		return slices.Contains(t.Exact, column) || slices.Contains(t.Translatable, column)
	})
}

// OrdersByRelevance reports whether the list orders the records that query
// finds by their relevance to its search, as a full-text search does while
// the list asks for no sort.
func (t *Table) OrdersByRelevance(query schema.TableQuery) bool {
	return query.Search != nil && len(query.Sort) == 0 && t.Searched().Mode == schema.SearchModeFullText &&
		len(searchTerms(*query.Search)) > 0
}

// Columns returns the columns of the model t that may hold NULL, its
// pointer fields, those of text, whose fields hold strings, and those of
// text whose type is the application's own, such as an enum, in order.
func Columns(t reflect.Type) (nullable, text, enums []string) {
	for _, field := range db.Fields(t) {
		typ := t.FieldByIndex(field.Index).Type
		if typ.Kind() == reflect.Pointer {
			nullable = append(nullable, field.Column)
			typ = typ.Elem()
		}
		if typ.Kind() == reflect.String {
			text = append(text, field.Column)
			if typ != reflect.TypeFor[string]() {
				enums = append(enums, field.Column)
			}
		}
	}

	return nullable, text, enums
}

// For returns the table as the user on ctx sees it, without the filters and
// the tabs whose VisibleFor refuses the user, and with the names of the
// columns that their VisibleFor withholds from the user, which it leaves out
// of its search, sorts, filters and rows. A table that searches its model's
// engine matches as Contains does for a user from whom it withholds a column
// of the engine's index. It is t when it leaves nothing out.
func (t *Table) For(ctx context.Context) (*Table, []string, error) {
	return t.ForClient(ctx, nil)
}

// WithholdAs withholds from each user the columns that own, the table of a
// lens's resource, withholds from them, but for those that t has itself.
func (t *Table) WithholdAs(own *Table) {
	for name, ability := range own.VisibleFor {
		if slices.ContainsFunc(t.Schema.Columns, func(column schema.Column) bool { return nameOf(schema.Component{Props: column.Props}) == name }) {
			continue
		}
		if t.VisibleFor == nil {
			t.VisibleFor = map[string]*Ability{}
		}
		t.VisibleFor[name] = ability
	}
}

// ForClient returns the table as For does, for a client that acts as the
// user on ctx, also without what without keeps out: its columns, what the
// table shows of its relationships, and every computed column, whose function
// may read one of them.
func (t *Table) ForClient(ctx context.Context, without *KeptOut) (*Table, []string, error) {
	t, err := t.offered(ctx)
	if err != nil {
		return nil, nil, err
	}
	withheld := t.keptOut(without)
	for name, visible := range t.VisibleFor {
		shown, err := visible.Allows(ctx)
		if err != nil {
			return nil, nil, err
		}
		if !shown {
			withheld = append(withheld, name)
		}
	}
	if len(withheld) == 0 {
		return t, nil, nil
	}
	slices.Sort(withheld)
	withheld = slices.Compact(withheld)
	// A filter, a group or a sort may name a relationship's column that no column of the table shows.
	out := func(name string) bool { return slices.Contains(withheld, name) || without.Holds(name) }
	narrowed := *t
	narrowed.Sortable = slices.DeleteFunc(slices.Clone(t.Sortable), out)
	narrowed.Searchable = slices.DeleteFunc(slices.Clone(t.Searchable), func(name string) bool {
		by := t.searchedBy[name]
		return out(name) || len(by) > 0 && !slices.ContainsFunc(by, func(name string) bool { return !out(name) })
	})
	// An engine matches a word in every text field of its index, so what it finds would tell the value of a withheld one.
	if slices.ContainsFunc(t.EngineText, func(name string) bool {
		return out(name) || slices.Contains(t.Searchable, name) && !slices.Contains(narrowed.Searchable, name)
	}) {
		narrowed.SearchMode = schema.SearchModeContains
	}
	narrowed.Individual = maps.Clone(t.Individual)
	for _, name := range withheld {
		delete(narrowed.Individual, name)
	}
	for name, searched := range narrowed.Individual {
		if !slices.ContainsFunc(searched.Columns, out) {
			continue
		}
		if searched.Columns = slices.DeleteFunc(slices.Clone(searched.Columns), out); len(searched.Columns)+len(searched.Related) == 0 {
			delete(narrowed.Individual, name)
			continue
		}
		narrowed.Individual[name] = searched
	}
	narrowed.SearchRelated = slices.DeleteFunc(slices.Clone(t.SearchRelated), func(column RelatedColumn) bool {
		if without.Holds(column.Name()) {
			return true
		}
		for _, name := range withheld {
			if related, ok := t.Related[name]; ok && related == column {
				return true
			}
		}
		return false
	})
	narrowed.Filters = slices.DeleteFunc(slices.Clone(t.Filters), func(filter Filter) bool { return out(filter.Column) || slices.ContainsFunc(filter.Tells, out) })
	narrowed.Groups = slices.DeleteFunc(slices.Clone(t.Groups), func(group Group) bool { return out(group.Name) || out(group.Column) })
	if level := narrowed.Schema.DefaultGroup; level != nil && !slices.ContainsFunc(narrowed.Groups, func(group Group) bool { return group.Name == level.Column }) {
		narrowed.Schema.DefaultGroup = nil
	}
	for i := range narrowed.Filters {
		f := &narrowed.Filters[i]
		if f.WithoutColumns != nil {
			if err := f.WithoutColumns(f, withheld); err != nil {
				return nil, nil, err
			}
		}
	}
	narrowed.Schema.DefaultSort, narrowed.Schema.DefaultSortThen = nil, nil
	for _, level := range t.defaultSort() {
		sort := schema.DefaultSort{Column: level.Name, Descending: level.Descending}
		switch {
		case out(level.Name):
		case narrowed.Schema.DefaultSort == nil:
			narrowed.Schema.DefaultSort = &sort
		default:
			narrowed.Schema.DefaultSortThen = append(narrowed.Schema.DefaultSortThen, sort)
		}
	}
	narrowed.Counts = maps.Clone(t.Counts)
	narrowed.Related = maps.Clone(t.Related)
	narrowed.Render = maps.Clone(t.Render)
	for _, name := range withheld {
		delete(narrowed.Counts, name)
		delete(narrowed.Related, name)
		delete(narrowed.Render, name)
	}
	narrowed.Aggregates = slices.DeleteFunc(slices.Clone(t.Aggregates), func(aggregate Aggregate) bool { return out(aggregate.Field.Column) })
	narrowed.Computed = slices.DeleteFunc(slices.Clone(t.Computed), func(computed Computed) bool { return out(computed.Name) })
	narrowed.Trends = slices.DeleteFunc(slices.Clone(t.Trends), func(trend Trend) bool { return out(trend.Field.Column) })
	narrowed.JoinRows = slices.DeleteFunc(slices.Clone(t.JoinRows), func(column JoinRowColumn) bool { return out(column.Field.Column) })
	narrowed.Cells = slices.DeleteFunc(slices.Clone(t.Cells), func(cell Cell) bool { return out(cell.Name) })
	narrowed.HideMaximums(out)
	narrowed.RelatedLinks = slices.DeleteFunc(slices.Clone(t.RelatedLinks), func(link RelatedLink) bool { return out(link.Name) })
	narrowed.RelatedPeeks = slices.DeleteFunc(slices.Clone(t.RelatedPeeks), func(peek RelatedPeek) bool { return out(peek.Name) })
	narrowed.Images = slices.DeleteFunc(slices.Clone(t.Images), func(image ImageColumn) bool { return out(image.Name) })
	narrowed.Editable = maps.Clone(t.Editable)
	if t.Board != nil && out(t.Board.Column) {
		narrowed.Board = nil
	}
	if t.Tree != nil && out(t.Tree.Parent.Column) {
		narrowed.Tree, narrowed.Reorder = nil, nil
	}
	narrowed.Calendar = t.Calendar.Without(out)
	narrowed.Summaries = maps.Clone(t.Summaries)
	for _, name := range withheld {
		delete(narrowed.Editable, name)
		delete(narrowed.Summaries, name)
	}

	return &narrowed, withheld, nil
}

// The table without the filters and the tabs whose VisibleFor refuses the user on ctx, or t itself.
func (t *Table) offered(ctx context.Context) (*Table, error) {
	offered := *t
	offered.Filters, offered.Tabs = nil, nil
	for _, filter := range t.Filters {
		if visible, err := filter.VisibleFor.isAllowed(ctx); err != nil {
			return nil, err
		} else if visible {
			offered.Filters = append(offered.Filters, filter)
		} else {
			offered.refusedFilters = append(offered.refusedFilters, filter.Name)
		}
	}
	for _, tab := range t.Tabs {
		if visible, err := tab.VisibleFor.isAllowed(ctx); err != nil {
			return nil, err
		} else if visible {
			offered.Tabs = append(offered.Tabs, tab)
		} else {
			offered.refusedTabs = append(offered.refusedTabs, tab.Name)
		}
	}
	if len(offered.refusedFilters)+len(offered.refusedTabs) == 0 {
		return t, nil
	}

	return &offered, nil
}

// The names of t's columns that without keeps out, and those that it names itself.
func (t *Table) keptOut(without *KeptOut) []string {
	if without == nil {
		return nil
	}
	names := slices.Clone(without.Fields)
	for _, column := range t.Schema.Columns {
		if name := nameOf(schema.Component{Props: column.Props}); without.Holds(name) {
			names = append(names, name)
		}
	}
	for _, computed := range t.Computed {
		names = append(names, computed.Name)
	}

	return names
}

// Withheld is what a table's schema leaves out for a user whom a VisibleFor
// refuses, as data: the filters and the tabs of their own, the columns, and of
// what a user without a column keeps, the filters and the groups by name, the constraints of the
// query builders by their filter's name and the default group, and whether
// the search looks in nothing the user may see, or matches as Contains does
// in place of the table's mode, which would read a withheld column. It is
// empty for a user who sees everything.
type Withheld struct {
	RefusedFilters []string `json:"refusedFilters,omitempty"`
	RefusedTabs    []string `json:"refusedTabs,omitempty"`

	Columns      []string                  `json:"columns,omitempty"`
	Filters      []string                  `json:"filters,omitempty"`
	Constraints  map[string]jsontext.Value `json:"constraints,omitempty"`
	Groups       []string                  `json:"groups,omitempty"`
	DefaultGroup *schema.DefaultSort       `json:"defaultGroup,omitzero"`
	Unsearchable bool                      `json:"unsearchable,omitzero"`
	Flat         bool                      `json:"flat,omitzero"`
	Contains     bool                      `json:"contains,omitzero"`
}

// Withheld returns what t's schema leaves out with columns, the columns that
// For withheld as it returned t.
func (t *Table) Withheld(columns []string) Withheld {
	if len(columns) == 0 {
		return Withheld{RefusedFilters: t.refusedFilters, RefusedTabs: t.refusedTabs}
	}
	withheld := Withheld{RefusedFilters: t.refusedFilters, RefusedTabs: t.refusedTabs, Columns: columns, DefaultGroup: t.Schema.DefaultGroup}
	withheld.Unsearchable = len(t.Searchable)+len(t.SearchRelated) == 0 && t.SearchQuery == nil
	withheld.Contains = t.Schema.SearchMode != "" && t.Searched().Mode == schema.SearchModeContains
	withheld.Flat = t.Schema.Tree != nil && t.Tree == nil
	for _, filter := range t.Filters {
		withheld.Filters = append(withheld.Filters, filter.Name)
		if filter.Constraints != nil {
			if withheld.Constraints == nil {
				withheld.Constraints = map[string]jsontext.Value{}
			}
			withheld.Constraints[filter.Name] = filter.Constraints
		}
	}
	for _, group := range t.Groups {
		withheld.Groups = append(withheld.Groups, group.Name)
	}

	return withheld
}

// Table returns declared, in any locale, without what is withheld.
func (w Withheld) Table(declared schema.Table) schema.Table {
	if len(w.RefusedFilters) > 0 {
		declared.Filters = slices.DeleteFunc(slices.Clone(declared.Filters), func(filter schema.Filter) bool { return slices.Contains(w.RefusedFilters, filter.Name) })
		declared.FiltersFormSchema = LaidOutFilters(declared)
	}
	if len(w.RefusedTabs) > 0 {
		declared.Tabs = slices.DeleteFunc(slices.Clone(declared.Tabs), func(tab schema.TableTab) bool { return slices.Contains(w.RefusedTabs, tab.Name) })
		if declared.DefaultTab != nil && slices.Contains(w.RefusedTabs, *declared.DefaultTab) {
			declared.DefaultTab = nil
		}
	}
	if len(w.Columns) == 0 {
		return declared
	}
	declared.Columns = slices.DeleteFunc(slices.Clone(declared.Columns), func(column schema.Column) bool {
		return slices.Contains(w.Columns, nameOf(schema.Component{Props: column.Props}))
	})
	declared.Filters = slices.DeleteFunc(slices.Clone(declared.Filters), func(filter schema.Filter) bool {
		return !slices.Contains(w.Filters, filter.Name)
	})
	declared.FiltersFormSchema = LaidOutFilters(declared)
	for i, filter := range declared.Filters {
		if kept, ok := w.Constraints[filter.Name]; ok {
			declared.Filters[i].Props = maps.Clone(filter.Props)
			declared.Filters[i].Props["constraints"] = keptConstraints(filter.Props["constraints"], kept)
		}
	}
	shown := func(name string) bool { return !slices.Contains(w.Columns, name) }
	declared.ColumnsLayout = ShownLayout(declared.ColumnsLayout, shown)
	declared.ColumnGroups = ShownColumnGroups(declared.ColumnGroups, shown)
	declared.Groups = slices.DeleteFunc(slices.Clone(declared.Groups), func(group schema.TableGroup) bool {
		return !slices.Contains(w.Groups, group.Name)
	})
	declared.DefaultGroup = w.DefaultGroup
	if declared.Board != nil && !shown(declared.Board.Column) {
		declared.Board = nil
	}
	declared.Calendar = ShownCalendar(declared.Calendar, func(name string) bool { return !shown(name) })
	if w.Flat {
		declared.Tree, declared.Reorderable = nil, nil
	}
	if w.Unsearchable {
		declared.Searchable, declared.SearchLabels = nil, nil
	}
	if w.Contains {
		declared.SearchMode = ""
	}

	return declared
}

// LaidOutFilters returns how table's filters form lays out the filters that
// table has, without a part that lays out none of them.
func LaidOutFilters(table schema.Table) []schema.FiltersFormComponent {
	var parts []schema.FiltersFormComponent
	for _, part := range table.FiltersFormSchema {
		part.Filters = slices.DeleteFunc(slices.Clone(part.Filters), func(name string) bool {
			return !slices.ContainsFunc(table.Filters, func(filter schema.Filter) bool { return filter.Name == name })
		})
		if len(part.Filters) > 0 {
			parts = append(parts, part)
		}
	}

	return parts
}

// SearchNames returns the labels of names, columns that ?search= looks in,
// in the locale of ctx.
func SearchNames(ctx context.Context, names []string) []string {
	labels := make([]string, len(names))
	for i, name := range names {
		labels[i] = i18n.AttributeLabel(name).Message(ctx)
	}

	return labels
}

// SearchLabels returns shown, a table as its user sees it, with the labels
// that its search input's placeholder names when they aren't those of its
// searchable columns alone: theirs, then unshown, the labels of what the
// search looks in that no column shows.
func SearchLabels(shown schema.Table, unshown []string) schema.Table {
	if len(unshown) == 0 || shown.Searchable == nil {
		return shown
	}
	var labels []string
	for _, column := range shown.Columns {
		var searchable bool
		var label string
		if json.Unmarshal(column.Props["searchable"], &searchable) == nil && searchable && json.Unmarshal(column.Props["label"], &label) == nil {
			labels = append(labels, label)
		}
	}
	shown.SearchLabels = slices.Compact(append(labels, unshown...))

	return shown
}

func keptConstraints(shown, kept jsontext.Value) jsontext.Value {
	var all, left []schema.QueryConstraint
	if json.Unmarshal(shown, &all) != nil || json.Unmarshal(kept, &left) != nil {
		return kept
	}
	encoded, err := json.Marshal(slices.DeleteFunc(all, func(constraint schema.QueryConstraint) bool {
		return !slices.ContainsFunc(left, func(other schema.QueryConstraint) bool { return other.Name == constraint.Name })
	}))
	if err != nil {
		return kept
	}

	return encoded
}

// SelectModals are the modals of a relationship select: an option form that
// creates a record to choose, one that edits the chosen one, and the related
// resource's table to choose from.
type SelectModals struct {
	CreateOptionForm, EditOptionForm, TableSelect bool
}

// Any reports whether the select opens a modal.
func (m SelectModals) Any() bool {
	return m != SelectModals{}
}

func (m SelectModals) optionForm() bool {
	return m.CreateOptionForm || m.EditOptionForm
}

// NamedSort is a sort that no column holds, which Order gives the list's
// query, of Callback's model, in a direction.
type NamedSort struct {
	Callback Callback
	Order    func(query rows.Rows, descending bool) rows.Rows
}

// Cell is a column whose State gives each record's cell its state, or nil
// for none. HasIcon is whether a function of the column gives its cells an
// icon.
type Cell struct {
	Name    string
	State   func(ctx context.Context, record any) (*schema.CellState, error)
	HasIcon bool
}

// RelatedLink is a column whose cells link to the record of Model that the
// relationship at Index of the list's model relates to each record.
type RelatedLink struct {
	Name  string
	Model reflect.Type
	Index []int
}

// Related returns the record that the list loaded for record, or nil for
// none.
func (l RelatedLink) Related(record any) any {
	related := reflect.ValueOf(record).Elem().FieldByIndex(l.Index)
	if related.Kind() != reflect.Pointer || related.IsNil() {
		return nil
	}

	return related.Interface()
}

// Editable is a column whose cells write its column through the resource's
// form field of the same name. A select column's write takes one of
// Options, or null when Clears; Disabled, when set, reports the records
// whose cell is read-only.
type Editable struct {
	Relationship   *CellRelationship
	InfiniteScroll bool
	Choice         bool
	Options        []string
	// DisabledOptions, when set, returns the options that the user on ctx
	// may not choose.
	DisabledOptions func(ctx context.Context) []string
	Clears          bool
	Disabled        func(record any) bool
	// End is the column that a move on the calendar writes beside this one,
	// "" for none.
	End string
	// Label is the column's header, or Message its label in a
	// request's language.
	Label   string
	Message func(ctx context.Context) string
}

// LabelIn returns the column's header in the locale of the request on ctx.
func (e Editable) LabelIn(ctx context.Context) string {
	if e.Message != nil {
		return e.Message(ctx)
	}

	return e.Label
}

// Reorder is the integer column that keeps a reorderable table's order,
// each record's position from 1, which runs from the last record down when
// Descending.
type Reorder struct {
	Column     string
	Index      []int
	Descending bool
}

// Position returns the position of the record at index in an order of count
// records.
func (o Reorder) Position(index, count int) int64 {
	if o.Descending {
		return int64(count - index)
	}

	return int64(index + 1)
}

// ImageColumn is an image column whose values are paths on Storage.
type ImageColumn struct {
	Name    string
	Storage files.Storage
	// Openable is whether the images open over the page.
	Openable bool
}

// Trend describes what a sparkline draws of a relationship's records: an
// aggregate of them per bucket of their date column, up to the current one.
type Trend struct {
	Field    Field
	Relation Relation
	Date     string
	// OfDays is whether Date holds days rather than moments.
	OfDays    bool
	Aggregate rows.Aggregate
	Calendar  rows.Calendar
	Last      int
	// Related is the model of the relationship's records.
	Related rows.Model
}

// Computed is a column whose value State computes from each record, a
// pointer to the model's struct, for the request on ctx.
type Computed struct {
	Name  string
	State func(ctx context.Context, record any) any
	// Load returns the values of records, a page's, in their order, nil for
	// one without, in place of State: values that the server reads at once.
	Load func(ctx context.Context, records []any) ([]any, error)
	// Lazy is whether the list's page holds the column's values apart from
	// its rows, which it asks for as they show.
	Lazy bool
}

// TableLabels are the words that a relation manager's table names one
// record and several with, in place of the related resource's: each the
// words as they read at boot and the label that each request reads.
type TableLabels struct {
	Model, Plural       string
	ModelKey, PluralKey *i18n.Label
}

// JoinRowColumn is a column of a belongs-to-many relationship's join row,
// the struct Row whose field Field is, which a relation manager's table
// shows beside each related record.
type JoinRowColumn struct {
	Row   reflect.Type
	Field Field
}

// Relations returns the relationships whose related records the list loads
// for its columns and for the group that query opens.
func (t *Table) Relations(query schema.TableQuery) []string {
	var relations []string
	for _, column := range t.Related {
		if !slices.Contains(relations, column.Relation) {
			relations = append(relations, column.Relation)
		}
	}
	if group, ok := t.OpenGroup(query); ok && group.Related != nil && !slices.Contains(relations, group.Related.Relation) {
		relations = append(relations, group.Related.Relation)
	}
	slices.Sort(relations)

	return relations
}

// Summary is a summary of a column's values: what it computes, and the
// type of the column's values, without a pointer, and whether that's an
// integer, which a sum reads exactly.
type Summary struct {
	Kind    schema.SummaryKind
	Type    reflect.Type
	Integer bool
	// Name is a custom summary's, and Aggregate the SQL that it selects
	// over the columns of the summed records.
	Name      string
	Aggregate db.Expr
	// Label, when set, returns the summary's label for
	// the request on ctx.
	Label func(ctx context.Context) string
	// Icons, for a count of an icon column's icons, is the values whose
	// records it counts, in the column's order.
	Icons []CountedIcon
}

// CustomSummaries returns the names of the custom summaries among
// summaries, in order, which only a model's query computes.
func CustomSummaries(summaries map[string][]Summary) []string {
	var names []string
	for _, column := range slices.Sorted(maps.Keys(summaries)) {
		for _, summary := range summaries[column] {
			if summary.Name != "" {
				names = append(names, summary.Name)
			}
		}
	}

	return names
}

// CountedIcon is a value whose records a count of an icon column's icons
// counts: as the column holds it, and as the records carry it.
type CountedIcon struct {
	Value any
	JSON  jsontext.Value
}

// ClickAction is the record action of type Type that a click on the cell of
// the column named Column runs.
type ClickAction struct {
	Column string
	Type   reflect.Type
}

// RelatedValue is a plugin's related value, which a field over a field of
// the model that no column holds loads and writes in rows of its own.
type RelatedValue interface {
	// Load returns the value of each of records, pointers to the model, in
	// their order.
	Load(ctx context.Context, records []any) ([]any, error)
	// Check checks value, which the request sent for check.Field, beside the
	// field's rules and record, a pointer to the model that an edit changes
	// or nil on create, before the save writes anything, or passes it for a
	// value that doesn't check itself.
	Check(ctx context.Context, record, value any, check RelatedCheck) error
	// Version returns what of value, the value that a record holds of the
	// field, versions the record's edit page, and false for a value that
	// doesn't say, which versions as the record's attributes hold it.
	Version(value any) (any, bool, error)
	// Save writes value, which the request sent for save.Field, beside
	// record, a pointer to the model, and returns the value's change, nil when
	// it stayed as it was.
	Save(ctx context.Context, record, value any, save RelatedSave) (*RelatedChange, error)
	// Abilities returns the abilities over the record that the value asks,
	// which the panel lists.
	Abilities() []*users.Named
	// Replicate gives replica, the record that a replicate created of
	// source, the value that source holds, or does nothing for a value that
	// doesn't copy itself.
	Replicate(ctx context.Context, source, replica any, save RelatedSave) error
	// Imports reports whether an import's column may write the value, which
	// Import reads from a cell.
	Imports() bool
	// Import returns the value that an import's cell writes, as the field's
	// input takes it.
	Import(ctx context.Context, cell string) (any, error)
}

// RelatedCheck is the save whose value a related value checks.
type RelatedCheck struct {
	// Field is the field's name, which an error of one of the value's items
	// starts with.
	Field string
	// Creates is whether the save creates the record.
	Creates bool
	// Upload finds the upload that token names, which the save's session
	// made for the field through the upload route and which waits still, or
	// returns false for a token that names none.
	Upload func(ctx context.Context, token string) (files.Token, bool, error)
}

// RelatedSave is the save that a related value writes in.
type RelatedSave struct {
	// Field is the field's name, which an error of one of the value's items
	// starts with.
	Field string
	// Created is whether the save created the record.
	Created bool
	// OnRollback keeps undo for once the save's transaction has rolled back.
	OnRollback func(undo func(ctx context.Context))
	// Upload takes the upload that token names, which the save's session
	// made for the field through the upload route and which waits still: it
	// goes once the save commits. A token that names none is the field's
	// error.
	Upload func(ctx context.Context, token string) (files.Token, error)
}

// RelatedChange is a related value's change, in what a reader recognizes.
type RelatedChange struct {
	Old, New any
}
