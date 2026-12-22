package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/pagination"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// SelectOption is an option that a choice field, a select column, a select
// filter or a select constraint offers, as Option gives it. A function that
// finds options for a request, such as OptionsFunc's, returns a
// schema.SelectOption, whose words it reads in the request's locale itself.
type SelectOption struct {
	// Value is the text that the option writes.
	Value string
	// Label is what the option shows: words, or a catalog's label, which
	// reads in the request's locale.
	Label i18n.Label
}

// Option returns the option that writes value and shows label, words or a
// catalog's label, which reads in the request's locale.
func Option[T i18n.Words](value string, label T) SelectOption {
	return SelectOption{Value: value, Label: i18n.LabelOf(label)}
}

// shownOptions returns options as they read at boot, and keeps a catalog's
// labels in keys for each request to read in its locale.
func shownOptions(options []SelectOption, keys *messages.Labels) []schema.SelectOption {
	shown := make([]schema.SelectOption, len(options))
	for i, option := range options {
		shown[i] = keys.Option(option.Value, option.Label)
	}

	return shown
}

// OptionGroup is a group of options under a heading, which
// [Select.OptionGroups] and [CheckboxList.OptionGroups] take.
type OptionGroup struct {
	label   i18n.Label
	options []schema.SelectOption
	keys    messages.Labels
}

// NewOptionGroup returns options under label, words or a catalog's label,
// which reads in the request's locale:
//
//	form.NewOptionGroup(catalog.Label("levels.hands_on")).EnumOptions(models.LevelBeginner, models.LevelIntermediate)
func NewOptionGroup[T i18n.Words](label T, options ...SelectOption) *OptionGroup {
	g := &OptionGroup{label: i18n.LabelOf(label)}
	g.options = shownOptions(options, &g.keys)

	return g
}

// EnumOptions adds values, such as constants of an enum type, labelled by
// their Label method, as [Select.EnumOptions] does.
func (g *OptionGroup) EnumOptions[E Labeled[T], T i18n.Words](values ...E) *OptionGroup {
	for _, value := range values {
		g.options = append(g.options, enumOption(value, &g.keys))
	}

	return g
}

// Labeled is a value with a label, such as a constant of an enum type,
// which a select offers with [Select.EnumOptions]: the option writes the
// value and shows its label, words or a catalog's label, which reads in the
// request's locale. An enum's constants may be its catalog's keys:
//
//	var kinds = i18n.NewCatalog("kinds", KindImage, KindVideo)
//
//	func (k Kind) Label() i18n.Label {
//		return kinds.Label(k)
//	}
type Labeled[T i18n.Words] interface {
	comparable
	Label() T
}

// Select is a field that chooses its column's value from options: fixed
// ones, the values of an enum type, the records of a related model, or ones
// that the server finds from other fields' values.
type Select struct {
	field[*Select]
	textKeys

	options    []schema.SelectOption
	optionKeys messages.Labels
	groups     []schema.OptionGroup
	groupKeys  messages.Labels
	// fixed is whether Options, EnumOptions or OptionGroups gave the
	// options, which a query may leave empty.
	fixed              bool
	disabledOptions    []string
	disabledFunc       func(value string) bool
	boolean            bool
	multiple           bool
	searchable         bool
	preload            bool
	ignoreRecord       bool
	minItems           *int
	maxItems           *int
	relationship       func(probe *bind.Probe, column bind.Field) (selectSource, error)
	link               func(probe *bind.Probe) (linked, error)
	pivot              db.Values
	pivotProblem       error
	titleColumn        string
	optionsFrom        []any
	optionsFunc        func(ctx context.Context, parents []string) ([]schema.SelectOption, error)
	searchResults      func(ctx context.Context, search string) ([]schema.SelectOption, error)
	resultLabels       func(ctx context.Context, values []string) ([]schema.SelectOption, error)
	descriptions       optionTexts
	icons              map[string]schema.Icon
	decorators         []decorator
	narrow             *narrowing
	searchColumns      []string
	optionLabel        *decorator
	optionsLimit       int
	reorderable        bool
	withoutWrapping    bool
	withoutPlaceholder bool
	// The records of the model that another field of the form names.
	morph                  *bind.Morph
	position               schema.SelectPosition
	prefix                 string
	prefixIcon             schema.Icon
	suffix                 string
	suffixIcon             schema.Icon
	searchDebounce         time.Duration
	messages               map[string]string
	processing             *int
	createOptionForm       bool
	createForm             *ownForm
	editOptionForm         bool
	tableSelect            bool
	distinctSiblingOptions bool
	codes                  *codes.Options
	// The setter of a select of codes that a select of others called.
	codeless string
}

// A form over a related model of its own, which a select's create option
// form shows in place of the related resource's.
type ownForm struct {
	model reflect.Type
	bind  func() (bind.Form, error)
}

type decorator struct {
	related  reflect.Type
	decorate func(ctx context.Context, record any, option *schema.SelectOption)
}

type narrowing struct {
	related, user reflect.Type
	narrow        func(ctx context.Context, query rows.Rows) rows.Rows
}

type selectSource struct {
	relationship *schema.Relationship
	related      reflect.Type
	exists       validation.Rule
	options      func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error)
	page         func(ctx context.Context, query bind.OptionsQuery, page pagination.Page) (*pagination.Paginator[schema.SelectOption], error)
	labels       func(ctx context.Context, base rows.Rows, values []string) ([]schema.SelectOption, error)
	holds        func(ctx context.Context, base rows.Rows, keys []any) (bool, error)
	records      *bind.Records
}

// NewSelect returns a field that chooses the value of the column of field,
// a pointer to a field of the probe that the resource's form function
// receives, from options that a setter gives:
//
//	form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published"))
func NewSelect[V any](field *V) *Select {
	s := &Select{processing: new(maxItemsForProcessing)}
	s.field = newField(s, field)

	return s
}

// NewTimeZoneSelect returns a field that chooses a time zone of the IANA
// database, such as Asia/Ho_Chi_Minh, which it shows with its offset from
// UTC. It writes the zone's name, and also takes a name that the database
// keeps for another, such as the Asia/Saigon that a browser may report.
func NewTimeZoneSelect[V any](field *V) *Select {
	return newCodeSelect(field, schema.CodeKindTimeZone)
}

// NewCountrySelect returns a field that chooses a country, writes its
// two-letter code of ISO 3166-1, such as VN, and shows its name in the
// viewer's language:
//
//	form.NewCountrySelect(&v.CountryCode).Preferred("VN", "SG").Required()
func NewCountrySelect[V any](field *V) *Select {
	return newCodeSelect(field, schema.CodeKindCountry)
}

// NewCurrencySelect returns a field that chooses a currency, writes its
// three-letter code of ISO 4217, such as VND, and shows its name in the
// viewer's language. It leaves out the codes of funds, metals and tests.
func NewCurrencySelect[V any](field *V) *Select {
	return newCodeSelect(field, schema.CodeKindCurrency)
}

// NewLanguageSelect returns a field that chooses a language, writes its BCP
// 47 tag and shows its name in the viewer's language. It offers the languages
// of two letters, such as vi, and Only any tag, such as pt-BR.
func NewLanguageSelect[V any](field *V) *Select {
	return newCodeSelect(field, schema.CodeKindLanguage)
}

func newCodeSelect[V any](field *V, kind schema.CodeKind) *Select {
	s := NewSelect(field)
	s.codes = &codes.Options{Kind: kind}

	return s
}

// Only makes a select of time zones, countries, currencies or languages
// offer these codes alone, as in Only("VN", "SG", "TH"), which a write must
// be among. The list is then short enough to need no search, which
// Searchable adds back. The panel fails to boot when the standard has no such
// code, or when one is named twice.
func (s *Select) Only(code string, others ...string) *Select {
	if s.codes == nil {
		s.codeless = "Only"
		return s
	}
	s.codes.Only = append([]string{code}, others...)

	return s
}

// Preferred makes a select of time zones, countries, currencies or languages
// show these codes first, in this order, before the others in the order of
// their names. The panel fails to boot when the select doesn't offer one, or
// when one is named twice.
func (s *Select) Preferred(code string, others ...string) *Select {
	if s.codes == nil {
		s.codeless = "Preferred"
		return s
	}
	s.codes.Preferred = append([]string{code}, others...)

	return s
}

// Options adds options after those that the select offers, in the order
// the select shows them.
func (s *Select) Options(options ...SelectOption) *Select {
	s.options = append(s.options, shownOptions(options, &s.optionKeys)...)
	s.fixed = true

	return s
}

// EnumOptions adds an option for each of values, such as each constant of
// an enum type, labelled by their Label method.
func (s *Select) EnumOptions[E Labeled[T], T i18n.Words](values ...E) *Select {
	for _, value := range values {
		s.options = append(s.options, enumOption(value, &s.optionKeys))
	}
	s.fixed = true

	return s
}

// OptionGroups adds options in groups under their headings, as
// NewOptionGroup("Engineering", form.Option("go", "Go")) gives them, after
// the groups that the select has. A catalog's heading and enum options read
// in the request's locale.
func (s *Select) OptionGroups(groups ...*OptionGroup) *Select {
	for _, group := range groups {
		label := s.groupKeys.Add(strconv.Itoa(len(s.groups)), group.label)
		s.groups = append(s.groups, schema.OptionGroup{Label: label, Options: slices.Clone(group.options)})
		for value, key := range group.keys {
			s.optionKeys.Add(value, key)
		}
	}
	s.fixed = true

	return s
}

// DisabledOptions shows the options of values without letting the user
// choose them, which the panel rejects too.
func (s *Select) DisabledOptions(values ...string) *Select {
	s.disabledOptions = append(s.disabledOptions, values...)

	return s
}

// DisabledOptionsFunc disables each fixed option whose value disabled
// reports, when the panel registers.
func (s *Select) DisabledOptionsFunc(disabled func(value string) bool) *Select {
	s.disabledFunc = disabled

	return s
}

// Boolean chooses Yes or No for a bool column.
func (s *Select) Boolean() *Select {
	s.boolean = true

	return s
}

// Multiple lets the user choose several options. The column must be a list,
// such as a db.JSON[[]string], which a select on such a column always
// writes, so this states it where the form is read.
func (s *Select) Multiple() *Select {
	s.multiple = true

	return s
}

// Searchable lets the user type to narrow the options: in the browser for
// fixed options, and through the server for a relationship's records.
func (s *Select) Searchable() *Select {
	s.searchable = true

	return s
}

// Preload loads a relationship's first options when the page opens, rather
// than as the user types.
func (s *Select) Preload() *Select {
	s.preload = true

	return s
}

// MinItems requires a multiple select to choose at least count options.
func (s *Select) MinItems(count int) *Select {
	s.minItems = new(count)

	return s
}

// MaxItems lets a multiple select choose at most count options.
func (s *Select) MaxItems(count int) *Select {
	s.maxItems = new(count)

	return s
}

// MaxItemsForProcessing refuses a request that chooses more than count
// options before any other rule reads them, in place of 500. It caps a
// select that chooses several.
func (s *Select) MaxItemsForProcessing(count int) *Select {
	s.processing = new(count)

	return s
}

// WithoutMaxItemsForProcessing reads a request however many options it
// chooses.
func (s *Select) WithoutMaxItemsForProcessing() *Select {
	s.processing = nil

	return s
}

// CreateOptionForm lets the user create a record to choose in a modal,
// through the form of the related model's resource in the panel, under its
// policy, validation and hooks, for a user whom that resource lets list and
// create its records and who may change the select. It takes a
// relationship select of a resource's form: anywhere else, a relation
// manager's form included, the panel fails to boot.
func (s *Select) CreateOptionForm() *Select {
	s.createOptionForm = true

	return s
}

// CreateOptionFormWith lets the user create a record to choose in a modal, as
// CreateOptionForm does, through the form that build returns over p, a probe
// of the related model, in place of its resource's:
//
//	form.NewSelect(&m.VenueID).Relationship(&m.Venue, "name").
//		CreateOptionFormWith(func(v *models.Venue) *form.Form {
//			return form.New(form.NewTextInput(&v.Name).Required())
//		})
//
// The record saves through the related resource's create, under its policy,
// with its hooks and events. The panel fails to boot when the form has a
// field that the resource's own form hasn't, or leaves out a column that a
// create needs.
func (s *Select) CreateOptionFormWith[R any](build func(p *R) *Form) *Select {
	s.createOptionForm = true
	s.createForm = &ownForm{model: reflect.TypeFor[R](), bind: func() (bind.Form, error) {
		probe, p := bind.NewProbe[R]()
		return build(p).BindForm(probe)
	}}

	return s
}

// EditOptionForm lets the user edit the chosen record in a modal, through
// the form of the related model's resource, which must let them update it.
// It takes a select of one relationship's record, in a resource's form.
func (s *Select) EditOptionForm() *Select {
	s.editOptionForm = true

	return s
}

// TableSelect lets the user choose from the table of the related model's
// resource in a modal: its columns, search, sort, filters and tabs, over the
// records that the select offers, without its actions. The select still
// searches its options as the user types. The table shows to a user whom
// that resource lets list its records and who may change the select. It
// takes a relationship select.
func (s *Select) TableSelect() *Select {
	s.tableSelect = true

	return s
}

// Relationship chooses a record of the model that relation, a pointer to
// the probe's field of a belongs-to relationship, points to, shown by its
// titleColumn, and writes its key to the field's column, the relationship's
// foreign key:
//
//	form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Searchable()
//
// The options come from the field-options endpoint, which searches the
// title column as the user types, within the scope of the related model's
// resource in the panel, and a write chooses one of them, or keeps the
// record's value.
func (s *Select) Relationship[R any](relation **R, titleColumn string) *Select {
	s.relationship = func(probe *bind.Probe, column bind.Field) (selectSource, error) {
		found, err := probe.Relation(relation)
		if err != nil {
			return selectSource{}, err
		}
		if found.Kind != "belongs_to" {
			return selectSource{}, fmt.Errorf("the %s relationship is a %s, which a select of the %s column can't write: Relationship takes a belongs_to", found.Name, found.Kind, column.Column)
		}
		if found.ForeignKey != column.Column {
			return selectSource{}, fmt.Errorf("the %s relationship's foreign key is %s, not the select's %s column", found.Name, found.ForeignKey, column.Column)
		}
		choices, err := s.choices(probe, rows.ModelOf[R](), titleColumn)
		if err != nil {
			return selectSource{}, err
		}
		records, err := bind.NewRecords(choices)
		if err != nil {
			return selectSource{}, err
		}

		return selectSource{
			relationship: &schema.Relationship{TitleAttribute: titleColumn},
			related:      reflect.TypeFor[R](),
			exists:       model.Exists[R](),
			options:      records.Options,
			page:         records.Page,
			labels:       records.Labels,
			holds:        records.Holds,
			records:      &records,
		}, nil
	}

	return s
}

// IgnoreRecord leaves the record being edited out of the options of a
// relationship to the form's own model, such as a section's parent, and
// refuses a save that chooses it.
func (s *Select) IgnoreRecord() *Select {
	s.ignoreRecord = true

	return s
}

// NewBelongsToManySelect returns a multiple select of the records that the
// belongs-to-many relationship of relation links, a pointer to the probe's
// field of it, shown by their titleColumn, whose join rows a write syncs:
//
//	form.NewBelongsToManySelect(&p.Tags, "name").Searchable()
//
// The options come from the field-options endpoint, within the scope of the
// related model's resource in the panel, and a write chooses among them.
func NewBelongsToManySelect[R any](relation *[]R, titleColumn string) *Select {
	s := &Select{multiple: true, titleColumn: titleColumn, processing: new(maxItemsForProcessing)}
	s.field = newField(s, relation)
	s.link = func(probe *bind.Probe) (linked, error) {
		choices, err := s.choices(probe, rows.ModelOf[R](), titleColumn)
		if err != nil {
			return linked{}, err
		}
		link, err := linkTo(relation, titleColumn)(probe)
		if err != nil {
			return linked{}, err
		}
		link.records, err = bind.NewRecords(choices)
		return link, err
	}
	s.column = func(probe *bind.Probe) (bind.Field, error) {
		link, err := s.link(probe)
		return link.field, err
	}

	return s
}

// PivotData writes the columns of row, a struct of the join table's columns
// such as a relation manager's JoinRowForm lays out, into the join row of
// each record that a NewBelongsToManySelect links, as model.SyncWith writes
// them: on the rows that a save adds and on those that it keeps:
//
//	form.NewBelongsToManySelect(&p.Tags, "name").PivotData(models.PostTag{Pinned: false})
//
// The panel fails to boot when row isn't a struct with a column, or the
// select links no records.
func (s *Select) PivotData[J any](row J) *Select {
	t := reflect.TypeFor[J]()
	if t.Kind() != reflect.Struct || len(db.Fields(t)) == 0 {
		s.pivotProblem = fmt.Errorf("its PivotData takes a %s: take a struct with a field for each column of the join table that it writes", t)
		return s
	}
	value := reflect.ValueOf(row)
	s.pivot = db.Values{}
	for _, field := range db.Fields(t) {
		s.pivot[field.Column] = value.FieldByIndex(field.Index).Interface()
	}

	return s
}

// Descriptions shows a line under the labels of the fixed options of their
// values: words, or a catalog's label, which reads in the request's locale.
func (s *Select) Descriptions[T i18n.Words](given map[string]T) *Select {
	s.descriptions = optionTextsOf("descriptions", given)

	return s
}

// Icons shows an icon before the labels of the fixed options of their
// values.
func (s *Select) Icons(icons map[string]schema.Icon) *Select {
	s.icons = icons

	return s
}

// OptionDescriptionFunc shows a line under each relationship option's label,
// which describe gives from its record, an R of the relationship.
func (s *Select) OptionDescriptionFunc[R any](describe func(ctx context.Context, record *R) string) *Select {
	s.decorators = append(s.decorators, decorator{related: reflect.TypeFor[R](), decorate: func(ctx context.Context, record any, option *schema.SelectOption) {
		if text := describe(ctx, rows.As[R](record)); text != "" {
			option.Description = new(text)
		}
	}})

	return s
}

// OptionImageFunc shows an image before each relationship option's label,
// such as a person's avatar, whose URL image gives from its record, an R of
// the relationship.
func (s *Select) OptionImageFunc[R any](image func(record *R) string) *Select {
	s.decorators = append(s.decorators, decorator{related: reflect.TypeFor[R](), decorate: func(_ context.Context, record any, option *schema.SelectOption) {
		if url := image(rows.As[R](record)); url != "" {
			option.Image = new(url)
		}
	}})

	return s
}

// QueryFunc narrows the records that a relationship select offers, and that
// a write may choose, to those of the query that narrow returns from the
// related model's query, within its resource's scope in the panel, for the
// user, such as the staff who verified their email:
//
//	s.QueryFunc(func(ctx context.Context, query *model.Builder[models.User], user *models.User) *model.Builder[models.User] {
//		return query.WhereNotNull("email_verified_at")
//	})
//
// The options keep their order by title after any order that narrow gives.
// The panel checks R against the relationship's model and U against its user
// type when it boots.
func (s *Select) QueryFunc[R any, U any](narrow func(ctx context.Context, query *model.Builder[R], user *U) *model.Builder[R]) *Select {
	s.narrow = &narrowing{related: reflect.TypeFor[R](), user: reflect.TypeFor[U](), narrow: bind.ChoicesNarrowedFor(narrow)}

	return s
}

// SearchableColumns searches the related model's columns as the user types,
// in place of a relationship select's title column, such as a person's name
// and email.
func (s *Select) SearchableColumns(columns ...string) *Select {
	s.searchColumns = append(s.searchColumns, columns...)

	return s
}

// OptionLabelFunc labels each relationship option with what label gives from
// its record, an R of the relationship, in place of its title, such as a
// person's name and email.
func (s *Select) OptionLabelFunc[R any](label func(ctx context.Context, record *R) string) *Select {
	s.optionLabel = &decorator{related: reflect.TypeFor[R](), decorate: func(ctx context.Context, record any, option *schema.SelectOption) {
		option.Label = label(ctx, rows.As[R](record))
	}}

	return s
}

// OptionsLimit loads at most limit of a relationship's options at a time,
// rather than 50.
func (s *Select) OptionsLimit(limit int) *Select {
	if limit < 1 {
		s.problems = append(s.problems, fmt.Errorf("a select loads %d options at a time: it loads one at least", limit))
	}
	s.optionsLimit = limit

	return s
}

// Reorderable lets the user reorder a multiple select's chosen options.
func (s *Select) Reorderable() *Select {
	s.reorderable = true

	return s
}

// SearchPrompt sets the text that a searchable select shows before the user
// types.
func (s *Select) SearchPrompt[T i18n.Words](text T) *Select {
	words, key := messages.WordsOf(text)
	s.set("searchPrompt", key)

	return s.message("searchPrompt", words)
}

// NoSearchResultsMessage sets the text shown when a search finds nothing.
func (s *Select) NoSearchResultsMessage[T i18n.Words](text T) *Select {
	words, key := messages.WordsOf(text)
	s.set("noSearchResultsMessage", key)

	return s.message("noSearchResults", words)
}

// NoOptionsMessage sets the text shown when the select has no options.
func (s *Select) NoOptionsMessage[T i18n.Words](text T) *Select {
	words, key := messages.WordsOf(text)
	s.set("noOptionsMessage", key)

	return s.message("noOptions", words)
}

// LoadingMessage sets the text shown while the options load.
func (s *Select) LoadingMessage[T i18n.Words](text T) *Select {
	words, key := messages.WordsOf(text)
	s.set("loadingMessage", key)

	return s.message("loading", words)
}

// SearchingMessage sets the text shown while a search runs.
func (s *Select) SearchingMessage[T i18n.Words](text T) *Select {
	words, key := messages.WordsOf(text)
	s.set("searchingMessage", key)

	return s.message("searching", words)
}

func (s *Select) message(key, text string) *Select {
	if s.messages == nil {
		s.messages = map[string]string{}
	}
	s.messages[key] = text

	return s
}

// Position opens the list of options above the select, with
// schema.SelectPositionTop, or below it, rather than where it fits.
func (s *Select) Position(position schema.SelectPosition) *Select {
	s.position = position

	return s
}

// WithoutOptionLabelWrapping keeps each option's label on one line.
func (s *Select) WithoutOptionLabelWrapping() *Select {
	s.withoutWrapping = true

	return s
}

// WithoutSelectablePlaceholder doesn't let the user choose the placeholder
// to clear the choice.
func (s *Select) WithoutSelectablePlaceholder() *Select {
	s.withoutPlaceholder = true

	return s
}

// Prefix shows text before the select.
func (s *Select) Prefix[T i18n.Words](text T) *Select {
	var key *i18n.Label
	s.prefix, key = messages.WordsOf(text)
	s.set("prefix", key)

	return s
}

// PrefixIcon shows an icon before the select.
func (s *Select) PrefixIcon(icon schema.Icon) *Select {
	s.prefixIcon = icon

	return s
}

// Suffix shows text after the select.
func (s *Select) Suffix[T i18n.Words](text T) *Select {
	var key *i18n.Label
	s.suffix, key = messages.WordsOf(text)
	s.set("suffix", key)

	return s
}

// SuffixIcon shows an icon after the select.
func (s *Select) SuffixIcon(icon schema.Icon) *Select {
	s.suffixIcon = icon

	return s
}

// SearchDebounce waits for the user to stop typing for wait before a
// relationship's search asks the server, in place of the renderer's wait.
func (s *Select) SearchDebounce(wait time.Duration) *Select {
	s.searchDebounce = wait

	return s
}

// OptionsFunc finds the options from the values of fields, other fields of
// the form, which the browser sends to the field-options endpoint as the
// user changes them, in order. A write chooses one of the options of the
// values that it submits, or on an edit, of the record's for a parent that
// it leaves out:
//
//	form.NewSelect(&p.City).OptionsFunc(func(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
//		return citiesOf(ctx, parents[0])
//	}, &p.Country)
func (s *Select) OptionsFunc(options func(ctx context.Context, parents []string) ([]schema.SelectOption, error), fields ...any) *Select {
	s.optionsFunc = options
	s.optionsFrom = fields

	return s
}

// SearchResultsFunc finds the options as the user types: search takes the
// search text and returns the options that match it, such as the first 50
// time zones whose name holds it. It runs on the server, so it may query
// the database or another service, and the page asks the field-options
// endpoint for them. The select labels its chosen values with
// OptionLabelsFunc, which the edit page and every write need, so the panel
// fails to boot without it:
//
//	form.NewSelect(&p.Timezone).
//		SearchResultsFunc(func(ctx context.Context, search string) ([]schema.SelectOption, error) {
//			return zonesMatching(search), nil
//		}).
//		OptionLabelsFunc(func(ctx context.Context, values []string) ([]schema.SelectOption, error) {
//			return zonesOf(values), nil
//		})
func (s *Select) SearchResultsFunc(search func(ctx context.Context, search string) ([]schema.SelectOption, error)) *Select {
	s.searchResults = search
	s.searchable = true

	return s
}

// OptionLabelsFunc labels the chosen values of a select whose options
// SearchResultsFunc finds: labels takes values, as the column, or a list
// column's items, holds them, and returns the option of each that the select
// offers, leaving out any other. The edit page labels the record's values
// with it before any search, and a write may only choose values that it
// labels.
func (s *Select) OptionLabelsFunc(labels func(ctx context.Context, values []string) ([]schema.SelectOption, error)) *Select {
	s.resultLabels = labels

	return s
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (s *Select) Default(value any) *Select {
	s.setDefault(value)

	return s
}

func (s *Select) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := s.columnOf(probe)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	kind := valueType(column.Type).Kind()
	// A select on a list column always writes a list.
	multiple := bind.IsList(column.Type) || s.link != nil
	if s.multiple && !multiple {
		problems = append(problems, fmt.Errorf("the %s select chooses several options, which its column, of type %s, can't hold: use a list column", column.Column, column.Type))
	}
	if s.boolean && kind != reflect.Bool {
		problems = append(problems, fmt.Errorf("the %s select chooses Yes or No, which its column, of type %s, can't hold: use a bool column", column.Column, column.Type))
	}
	if (s.minItems != nil || s.maxItems != nil) && !multiple {
		problems = append(problems, fmt.Errorf("the %s select bounds how many options it chooses, which needs a list column", column.Column))
	}

	var source selectSource
	if s.relationship != nil {
		source, err = s.relationship(probe, column)
		if err != nil {
			problems = append(problems, err)
		}
	}
	var optionsFrom *schema.OptionsFrom
	if s.optionsFunc != nil {
		parents, err := s.parents(probe)
		if err != nil {
			problems = append(problems, err)
		}
		optionsFrom = &schema.OptionsFrom{Fields: parents}
		source.options = func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			// A parent that the request leaves out has no value yet, and a
			// parent without a value offers no options.
			values := make([]string, len(parents))
			copy(values, query.Parents)
			if slices.Contains(values, "") {
				return nil, nil
			}
			return s.optionsFunc(ctx, values)
		}
	}
	if s.searchResults != nil {
		if s.resultLabels == nil {
			problems = append(problems, fmt.Errorf("the %s select finds its options with SearchResultsFunc and labels none of its values: add OptionLabelsFunc, which labels the record's values and checks a write's", column.Column))
		}
		if len(s.disabledOptions) > 0 || s.disabledFunc != nil {
			problems = append(problems, fmt.Errorf("the %s select disables options, which SearchResultsFunc finds as the user types: drop DisabledOptions and DisabledOptionsFunc", column.Column))
		}
		source.options = func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			return s.searchResults(ctx, query.Search)
		}
		if s.resultLabels != nil {
			source.labels = func(ctx context.Context, _ rows.Rows, values []string) ([]schema.SelectOption, error) {
				return s.resultLabels(ctx, values)
			}
		}
	} else if s.morph != nil {
		optionsFrom = &schema.OptionsFrom{Fields: []string{s.morph.Kind.Column}}
		source.options = func(context.Context, bind.OptionsQuery) ([]schema.SelectOption, error) { return nil, nil }
	} else if s.resultLabels != nil {
		problems = append(problems, fmt.Errorf("the %s select labels values with OptionLabelsFunc, which only the options of SearchResultsFunc need: call SearchResultsFunc", column.Column))
	}
	var link linked
	if s.link != nil {
		if link, err = s.link(probe); err != nil {
			problems = append(problems, err)
		}
	}
	if s.pivotProblem != nil {
		problems = append(problems, fmt.Errorf("the %s select: %w", column.Column, s.pivotProblem))
	}
	if s.pivot != nil && s.link == nil {
		problems = append(problems, fmt.Errorf("the %s select writes join-row columns with PivotData, which only a NewBelongsToManySelect links: remove PivotData", column.Column))
	}
	if (len(s.decorators) > 0 || s.narrow != nil || len(s.searchColumns) > 0 || s.optionLabel != nil || s.optionsLimit != 0 || s.ignoreRecord) && s.relationship == nil && s.link == nil {
		problems = append(problems, fmt.Errorf("the %s select narrows, searches, labels, describes or leaves a record out of its relationship's options, but it has no relationship: call Relationship", column.Column))
	}
	if s.codes != nil {
		problems = append(problems, s.codeProblems(column)...)
	} else if s.codeless != "" {
		problems = append(problems, fmt.Errorf("the %s select calls %s, which names codes of NewTimeZoneSelect, NewCountrySelect, NewCurrencySelect or NewLanguageSelect: drop it", column.Column, s.codeless))
	}
	sources := 0
	for _, set := range []bool{s.codes != nil, s.fixed, s.boolean, s.relationship != nil || s.link != nil, s.optionsFunc != nil, s.searchResults != nil, s.morph != nil} {
		if set {
			sources++
		}
	}
	if sources != 1 {
		problems = append(problems, fmt.Errorf("the %s select needs one source of options: Options, EnumOptions, OptionGroups, Boolean, Relationship, OptionsFunc or SearchResultsFunc", column.Column))
	}

	options := slices.Clone(s.options)
	for i, option := range options {
		if text, ok := s.descriptions.words[option.Value]; ok {
			options[i].Description = new(text)
		}
		if icon, ok := s.icons[option.Value]; ok {
			options[i].Icon = icon
		}
	}
	fixed := slices.Clone(options)
	for _, group := range s.groups {
		fixed = append(fixed, group.Options...)
	}
	described := choices{options: fixed}
	problems = append(problems, described.check(column.Column, column.Type, map[string]map[string]bool{"description": keysOf(s.descriptions.words), "icon": keysOf(s.icons)})...)
	disabled := slices.Clone(s.disabledOptions)
	if s.disabledFunc != nil {
		for _, option := range fixed {
			if s.disabledFunc(option.Value) && !slices.Contains(disabled, option.Value) {
				disabled = append(disabled, option.Value)
			}
		}
	}

	if (s.createOptionForm || s.editOptionForm) && s.relationship == nil && s.link == nil {
		problems = append(problems, fmt.Errorf("the %s select has an option form, which creates or edits a related record: call Relationship", column.Column))
	}
	if s.tableSelect && s.relationship == nil && s.link == nil {
		problems = append(problems, fmt.Errorf("the %s select chooses from a table, which lists the related model's records: call Relationship", column.Column))
	}
	var createForm *bind.Form
	if s.createForm != nil {
		bound, err := s.createForm.bind()
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s select's CreateOptionFormWith: %w", column.Column, err))
		}
		createForm = &bound
		chosen := source.related
		if s.link != nil {
			chosen = link.related
		}
		if chosen != nil && chosen != s.createForm.model {
			problems = append(problems, fmt.Errorf("the %s select's CreateOptionFormWith builds a form of %s, but the select chooses records of %s: take a *%s", column.Column, s.createForm.model, chosen, chosen.Name()))
		}
	}
	if s.editOptionForm && multiple {
		problems = append(problems, fmt.Errorf("the %s select chooses several records, whose EditOptionForm can't tell which to edit: keep CreateOptionForm", column.Column))
	}

	var own []validation.Rule
	switch {
	case multiple:
		if s.processing != nil {
			own = append(own, itemsCap{max: *s.processing})
		}
		own = append(own, rule.List)
		if s.minItems != nil {
			own = append(own, rule.Min(*s.minItems))
		}
		if s.maxItems != nil {
			own = append(own, rule.Max(*s.maxItems))
		}
	case s.boolean:
		own = append(own, sentBoolean)
	}
	var allowed []string
	if s.fixed {
		for _, option := range fixed {
			if !slices.Contains(disabled, option.Value) {
				allowed = append(allowed, option.Value)
			}
		}
		own = append(own, in(allowed...))
	}
	if s.codes != nil {
		own = append(own, in(s.codes.Accepted()...))
	}
	resolved, err := s.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if resolved.base.Default, err = bind.OptionValue(resolved.base.Default); err != nil {
		problems = append(problems, err)
	}
	if s.fixed {
		problems = append(problems, defaultProblem(column.Column, resolved.base.Default, allowed))
	}
	if s.codes != nil {
		problems = append(problems, defaultProblem(column.Column, resolved.base.Default, s.codes.Accepted()))
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	sel := &schema.Select{
		FieldBase:       resolved.base,
		Options:         options,
		Position:        s.position,
		PrefixIcon:      s.prefixIcon,
		SuffixIcon:      s.suffixIcon,
		OptionGroups:    s.groups,
		DisabledOptions: disabled,
		Relationship:    source.relationship,
		OptionsFrom:     optionsFrom,
	}
	if s.codes != nil {
		sel.OptionsSource = s.codes.Source()
	}
	if s.link != nil {
		sel.Relationship = relationshipOf(s.titleColumn)
	}
	if s.preload && sel.Relationship != nil {
		sel.Relationship.Preload = new(true)
	}
	if s.ignoreRecord {
		sel.Relationship.IgnoreRecord = new(true)
	}
	if multiple {
		if sel.Default == nil {
			sel.Default = []byte("[]")
		}
		sel.MinItems = s.minItems
		sel.MaxItems = s.maxItems
	}
	setFlags(map[**bool]bool{
		&sel.Boolean:                      s.boolean,
		&sel.Multiple:                     multiple,
		&sel.Searchable:                   s.searchable || s.codes != nil && s.codes.Only == nil,
		&sel.SearchResults:                s.searchResults != nil || s.morph != nil,
		&sel.Nullable:                     isNullable(column.Type) && s.link == nil,
		&sel.Reorderable:                  s.reorderable,
		&sel.DistinctSiblingOptions:       s.distinctSiblingOptions,
		&sel.WithoutOptionLabelWrapping:   s.withoutWrapping,
		&sel.WithoutSelectablePlaceholder: s.withoutPlaceholder,
	})
	for value, text := range map[**string]string{
		&sel.SearchPrompt:           s.messages["searchPrompt"],
		&sel.NoSearchResultsMessage: s.messages["noSearchResults"],
		&sel.NoOptionsMessage:       s.messages["noOptions"],
		&sel.LoadingMessage:         s.messages["loading"],
		&sel.SearchingMessage:       s.messages["searching"],
		&sel.Prefix:                 s.prefix,
		&sel.Suffix:                 s.suffix,
	} {
		if text != "" {
			*value = new(text)
		}
	}
	if s.searchDebounce > 0 {
		sel.SearchDebounce = new(s.searchDebounce.Milliseconds())
	}
	input := resolved.input
	input.Choice = true
	if s.narrow != nil {
		input.NarrowsFor = s.narrow.user
	}
	input.Modals = bind.SelectModals{CreateOptionForm: s.createOptionForm, EditOptionForm: s.editOptionForm, TableSelect: s.tableSelect}
	input.CreateForm = createForm
	input.IgnoresRecord = s.ignoreRecord
	if s.link != nil {
		input = link.input(input)
		input.Link.Pivot = s.pivot
		input.Holds = link.records.Holds
		if s.tableSelect {
			input.Records = &link.records
		}
		component, err := schema.ComponentOf(schema.BuiltinComponent{Select: sel})
		return component, []bind.Input{input}, err
	}
	input.Wire, input.Dehydrate = unwrapped(column.Type)
	withoutEmptyChoice(&input, column.Type, described.values())
	input.Related = source.related
	input.Exists = source.exists
	input.Options, input.OptionsPage = source.options, source.page
	input.OptionLabels = source.labels
	input.SearchResults = s.searchResults != nil
	input.Holds = source.holds
	input.Codes = s.codes
	if s.tableSelect {
		input.Records = source.records
	}
	input.Morph = s.morph
	if s.optionsFunc != nil {
		input.Parents = optionsFrom.Fields
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{Select: sel})

	return component, []bind.Input{input}, err
}

func (s *Select) codeProblems(column bind.Field) []error {
	var problems []error
	if !bind.IsCode(column.Type) {
		problems = append(problems, fmt.Errorf("the %s select writes a code, which its column, of type %s, can't hold: use a text column or a list of text", column.Column, column.Type))
	}
	if err := s.codes.Check(); err != nil {
		problems = append(problems, fmt.Errorf("the %s select %w", column.Column, err))
	}
	if len(s.disabledOptions) > 0 || s.disabledFunc != nil {
		problems = append(problems, fmt.Errorf("the %s select disables options, which are the codes of a standard: name those that it offers with Only", column.Column))
	}

	return problems
}

func (s *Select) parents(probe *bind.Probe) ([]string, error) {
	if len(s.optionsFrom) == 0 {
		return nil, errors.New("OptionsFunc names no field that the options depend on")
	}
	var parents []string
	for _, ptr := range s.optionsFrom {
		column, err := probe.Resolve(ptr)
		if err != nil {
			return nil, err
		}
		parents = append(parents, column.Column)
	}

	return parents, nil
}

func (s *Select) choices(probe *bind.Probe, related rows.Model, titleColumn string) (bind.Choices, error) {
	if s.ignoreRecord && related.Type() != probe.Type() {
		return bind.Choices{}, fmt.Errorf("the select leaves out the record being edited, which isn't among its options of another model, %s: drop IgnoreRecord", related.Type())
	}
	choices := bind.Choices{Model: related, Title: titleColumn, Search: s.searchColumns, Limit: max(s.optionsLimit, 0), IgnoreRecord: s.ignoreRecord}
	for _, decorator := range s.decorators {
		if err := decorator.check(related); err != nil {
			return bind.Choices{}, err
		}
		choices.Decorate = append(choices.Decorate, decorator.decorate)
	}
	if label := s.optionLabel; label != nil {
		if err := label.check(related); err != nil {
			return bind.Choices{}, err
		}
		choices.Label = func(ctx context.Context, record any) string {
			option := schema.SelectOption{}
			label.decorate(ctx, record, &option)
			return option.Label
		}
	}
	if narrow := s.narrow; narrow != nil {
		if narrow.related != related.Type() {
			return bind.Choices{}, fmt.Errorf("the select's QueryFunc narrows a query of %s, but the relationship's records are %s", narrow.related, related.Type())
		}
		choices.Narrow = narrow.narrow
	}

	return choices, nil
}

func (d decorator) check(related rows.Model) error {
	if d.related != related.Type() {
		return fmt.Errorf("an option's function takes records of type %s, but the relationship's are %s", d.related, related.Type())
	}

	return nil
}

// DistinctSiblingOptions disables choices taken by other items in the list.
// It also applies Distinct so the server rejects the later duplicate.
func (s *Select) DistinctSiblingOptions() *Select {
	s.distinctSiblingOptions = true

	return s.Distinct()
}

func (s *Select) optionLabels() messages.Labels {
	return s.optionKeys
}

func (s *Select) optionDescriptions() messages.Labels {
	return s.descriptions.keys
}

// The groups' headings and options in a request's locale, where a catalog
// gives some.
func (s *Select) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	if len(s.groups) == 0 || len(s.groupKeys) == 0 && len(s.optionKeys) == 0 {
		return nil
	}
	groups, headings, options := s.groups, s.groupKeys, s.optionKeys

	return func(ctx context.Context) (map[string]any, error) {
		words, headingWords := options.In(ctx), headings.In(ctx)
		shown := make([]schema.OptionGroup, len(groups))
		for i, group := range groups {
			shown[i] = schema.OptionGroup{Label: group.Label, Options: bind.LabelOptions(group.Options, words)}
			if heading, ok := headingWords[strconv.Itoa(i)]; ok {
				shown[i].Label = heading
			}
		}
		return map[string]any{"optionGroups": shown}, nil
	}
}
