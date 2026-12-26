package table

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/textformat"
	"halogenhq.dev/halogen/schema"
)

// TextColumn shows a column's value as text: as it is, as a date, a sum of
// money or a number in the page's locale, as a badge, or as a list. Its
// format's setters, such as Badge, Date, Money and Limit, are a text
// entry's too.
type TextColumn struct {
	column[*TextColumn]
	formatter

	description  any
	wrap         bool
	placeholder  string
	tooltip      string
	defaultText  any
	cells        cells
	action       reflect.Type
	withoutClick bool
	summaries    []summary
	lazy         bool
	newTab       bool
	toRelated    bool
	peek         *bind.Peek
	icons        []schema.ValueIcon
	translatable bool
}

// Translatable shows a translatable column's value in the list's content
// locale, which a switcher above the table picks and the list keeps in its
// query as ?locale=vi. The panel's TranslationDriver reads the value, and a
// value that it fell back to another locale for is marked with that locale.
// A sort orders by the content locale's value, and a search looks in it and
// in the driver's fallback locale. The column's field is a db.JSON[any]:
//
//	table.NewTextColumn(&p.Summary).Translatable().Sortable().Searchable()
//
// The panel fails to boot without content locales or a driver, and when the
// driver doesn't translate the column.
func (c *TextColumn) Translatable() *TextColumn {
	c.translatable = true

	return c
}

// Its own name keeps the embedded setters' type unexported.
type formatter = textformat.Formatter[*TextColumn]

func newTextColumn(ptr any) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn(c, ptr)
	textformat.Init(&c.formatter, c)

	return c
}

// NewTextColumn returns a column that shows the column of field, a pointer
// to a field of the probe that the resource's table function receives:
//
//	table.NewTextColumn(&p.Name)
//
// Its label derives from the column's name, "Name" for name.
//
// field may point into the record of a relationship to one, one level deep,
// as in table.NewTextColumn(&p.Author.Name): the column shows the related
// record's value, or nothing without a related record. It is named after the
// relationship and the column, author__name. The list searches it, and sorts
// it through a belongs_to relationship alone, with the records that relate
// none last in both directions, unless it pages by cursor.
// [NewRelationshipTextColumn] shows a column of a relationship to several.
func NewTextColumn[V any](field *V) *TextColumn {
	return newTextColumn(field)
}

// NewRelationshipTextColumn returns a column that shows the list of the
// values of column, a column of the records that relation, a pointer to the
// probe's field of a relationship to several, relates to each record:
//
//	table.NewRelationshipTextColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name })
//
// List, Bulleted and LimitList format the list, which leaves out the records
// in the trash of the related model's resource. The column's setters are
// checked against a list of the column's type.
//
// The column is named after the relationship and the column, tags__name. The
// list searches it, and can't sort by it. [NewTextColumn] shows a column of a
// relationship to one record.
func NewRelationshipTextColumn[R, V any](relation *[]R, column func(record *R) *V) *TextColumn {
	c := newTextColumn(relation)
	c.kind = kindRelated
	c.relates(bind.RelatedBy(column))

	return c
}

// NewCountTextColumn returns a column that shows how many records relation,
// a pointer to the probe's field of a relationship, relates to each record:
//
//	table.NewCountTextColumn(&p.Comments)
//
// The column is named after the relationship and _count, comments_count,
// which the model holds in its field tagged model:"count" and named for the
// relationship and Count, as Laravel Go loads a count:
//
//	CommentsCount *int64 `json:"comments_count,omitzero" model:"count"`
//
// A list sorts by the count, with no related records as 0, unless it pages
// by cursor.
func NewCountTextColumn[R any](relation *R) *TextColumn {
	c := newTextColumn(relation)
	c.kind = kindCount

	return c
}

// NewExistsTextColumn returns a column that shows whether relation, a
// pointer to the probe's field of a relationship, relates any record to
// each record, as Yes or No in the viewer's language. The column is named
// after the relationship and _exists, comments_exists, which the model holds
// in its field tagged model:"exists=comments":
//
//	CommentsExists *bool `json:"comments_exists,omitzero" model:"exists=comments"`
//
// [NewExistsIconColumn] shows it as a check or a cross.
func NewExistsTextColumn[R any](relation *R) *TextColumn {
	c := newTextColumn(relation)
	c.kind = kindExists

	return c
}

// NewSumTextColumn returns a column that shows the sum of column over the
// records that relation, a pointer to the probe's field of a relationship,
// relates to each record, which is 0 when there are none. The column is
// named after the relationship, _sum_ and the column, comments_sum_votes,
// which the model holds in its field tagged model:"sum=comments.votes":
//
//	CommentsSumVotes *int64 `json:"comments_sum_votes,omitzero" model:"sum=comments.votes"`
func NewSumTextColumn[T, R, V any](relation *T, column func(record *R) *V) *TextColumn {
	c := newTextColumn(relation)
	c.kind = kindSum
	c.relates(bind.RelatedBy(column))

	return c
}

// NewAvgTextColumn returns a column that shows the average of column over
// the records that relation, a pointer to the probe's field of a
// relationship, relates to each record, or nothing when none has a value.
// The column is named after the relationship, _avg_ and the column,
// comments_avg_rating, which the model holds in its field tagged
// model:"avg=comments.rating":
//
//	CommentsAvgRating *float64 `json:"comments_avg_rating,omitzero" model:"avg=comments.rating"`
func NewAvgTextColumn[T, R, V any](relation *T, column func(record *R) *V) *TextColumn {
	c := newTextColumn(relation)
	c.kind = kindAvg
	c.relates(bind.RelatedBy(column))

	return c
}

// NewMaxTextColumn returns a column that shows the largest value of column
// over the records that relation, a pointer to the probe's field of a
// relationship, relates to each record, or nothing when none has a value.
// The column is named after the relationship, _max_ and the column,
// comments_max_created_at, which the model holds in its field tagged
// model:"max=comments.created_at", a pointer to the column's type:
//
//	CommentsMaxCreatedAt *time.Time `json:"comments_max_created_at,omitzero" model:"max=comments.created_at"`
func NewMaxTextColumn[T, R, V any](relation *T, column func(record *R) *V) *TextColumn {
	c := newTextColumn(relation)
	c.kind = kindMax
	c.relates(bind.RelatedBy(column))

	return c
}

// NewMinTextColumn returns a column that shows the smallest value of column
// over the records that relation, a pointer to the probe's field of a
// relationship, relates to each record, or nothing when none has a value.
// The column is named after the relationship, _min_ and the column,
// comments_min_created_at, which the model holds in its field tagged
// model:"min=comments.created_at", a pointer to the column's type:
//
//	CommentsMinCreatedAt *time.Time `json:"comments_min_created_at,omitzero" model:"min=comments.created_at"`
func NewMinTextColumn[T, R, V any](relation *T, column func(record *R) *V) *TextColumn {
	c := newTextColumn(relation)
	c.kind = kindMin
	c.relates(bind.RelatedBy(column))

	return c
}

// NewComputedTextColumn returns a column named name that shows what state
// computes from each record for the request on ctx, which the list sorts by
// the columns that SortableBy names and searches through those that
// SearchableBy names:
//
//	table.NewComputedTextColumn("words", func(_ context.Context, p *models.Post) int { return wordCount(p.Content) })
//
// Its setters are checked against V, as a column's are against its field's
// type, so a V of any takes no date, list or text format. A value that
// doesn't encode as JSON shows nothing.
func NewComputedTextColumn[M, V any](name string, state func(ctx context.Context, record *M) V) *TextColumn {
	c := newTextColumn(nil)
	c.kind, c.name, c.model, c.computed = kindComputed, name, reflect.TypeFor[M](), reflect.TypeFor[V]()
	c.state = func(ctx context.Context, record any) any { return state(ctx, rows.As[M](record)) }

	return c
}

// NewLoadedTextColumn returns a column named name that shows what load reads
// at once for the records of a page: values that another service holds, such
// as a post's page views in an analytics API:
//
//	table.NewLoadedTextColumn("page_views", func(p *models.Post) int64 { return p.ID }, analytics.PageViews)
//
// load takes the keys that key gives the page's records and returns a map
// from each key to its value, and a record whose key the map lacks shows
// nothing.
//
// The column is [TextColumn.Lazy]: the cell shows a placeholder until the
// table shows and asks for its page's values, so the rows don't wait for the
// service. A relation manager's and a table widget's rows, which carry their
// lazy values with them, show none. The list can't sort or search it.
func NewLoadedTextColumn[M any, K comparable, V any](name string, key func(record *M) K, load func(ctx context.Context, keys []K) (map[K]V, error)) *TextColumn {
	c := NewComputedTextColumn(name, func(context.Context, *M) *V { return nil }).Lazy()
	c.computed = reflect.TypeFor[V]()
	c.load = func(ctx context.Context, records []any) ([]any, error) {
		keys := make([]K, len(records))
		for at, record := range records {
			keys[at] = key(rows.As[M](record))
		}
		found, err := load(ctx, keys)
		if err != nil {
			return nil, err
		}
		values := make([]any, len(records))
		for at, key := range keys {
			if value, ok := found[key]; ok {
				values[at] = value
			}
		}

		return values, nil
	}

	return c
}

// RelatedLoader is what a related value loads for a page's records, as a
// form.RelatedValue does.
type RelatedLoader[M, V any] interface {
	Load(ctx context.Context, records []*M) ([]V, error)
}

// NewRelatedTextColumn returns a column that shows what value, a plugin's
// form.RelatedValue, loads for the records of a page, under name, with one
// Load for the page, such as a type of tags that the plugin keeps in rows of
// its own. The column is [TextColumn.Lazy], as [NewLoadedTextColumn]'s is.
func NewRelatedTextColumn[M, V any](name string, value RelatedLoader[M, V]) *TextColumn {
	c := NewComputedTextColumn(name, func(context.Context, *M) *V { return nil }).Lazy()
	c.computed = reflect.TypeFor[V]()
	c.load = loadRelated(value)

	return c
}

func loadRelated[M, V any](value RelatedLoader[M, V]) func(ctx context.Context, records []any) ([]any, error) {
	return func(ctx context.Context, records []any) ([]any, error) {
		typed := make([]*M, len(records))
		for at, record := range records {
			typed[at] = rows.As[M](record)
		}
		found, err := value.Load(ctx, typed)
		if err != nil {
			return nil, err
		}
		values := make([]any, len(records))
		for at := range values {
			if at < len(found) {
				values[at] = found[at]
			}
		}

		return values, nil
	}
}

// NewJoinRowTextColumn returns a column of a relation manager's table that
// shows the column of the join row that links each record to the owner,
// which field returns of the join row's struct J, as a pointer to its field:
//
//	table.NewJoinRowTextColumn(func(m *models.Membership) *string { return &m.Level })
//
// J's fields are columns of the belongs_to_many relationship's join table,
// each tagged with its column's name in JSON. The manager reads each page's
// join rows with one more query, and a record shows the column under its
// name, which no column of the related model may share. The list neither
// sorts nor searches by it, and a resource's own table can't show it.
func NewJoinRowTextColumn[J, V any](field func(row *J) *V) *TextColumn {
	c := newTextColumn(nil)
	c.ofJoinRow(reflect.TypeFor[J](), func() (any, any) {
		row := new(J)
		return row, field(row)
	})

	return c
}

// SortableBy lets a computed column's header sort the table by it, which
// orders the records by the model's columns of fields, pointers to fields
// of the probe, in turn.
func (c *TextColumn) SortableBy(fields ...any) *TextColumn {
	c.sortableBy(fields)

	return c
}

// SearchableBy makes the table's search look in a computed column through
// the model's columns of fields, pointers to fields of the probe, that it
// is computed from, such as a name from the first and the last name.
func (c *TextColumn) SearchableBy(fields ...any) *TextColumn {
	c.searchableBy(fields)

	return c
}

// Description shows the value of the column of field, a pointer to another
// field of the probe, under the cell's text, such as a post's excerpt under
// its title.
func (c *TextColumn) Description[V any](field *V) *TextColumn {
	c.description = field

	return c
}

// Wrap wraps the cell's text onto more lines rather than cutting it, as
// LineClamp does too.
func (c *TextColumn) Wrap() *TextColumn {
	c.wrap = true

	return c
}

// Placeholder sets the text of a cell without a value.
func (c *TextColumn) Placeholder[T i18n.Words](placeholder T) *TextColumn {
	var key *i18n.Label
	c.placeholder, key = messages.WordsOf(placeholder)
	c.texts.set("placeholder", key)

	return c
}

// DivideBy divides the value by divisor before it shows, as 100 for an
// amount stored in cents.
func (c *TextColumn) DivideBy(divisor int64) *TextColumn {
	if divisor <= 0 {
		c.problems = append(c.problems, fmt.Errorf("a column can't divide by %d", divisor))
	}
	textformat.Number(&c.formatter).DivideBy = new(divisor)

	return c
}

// MoneyFunc shows the number as an amount of the currency that currency
// returns for each record, an ISO 4217 code such as "JPY", in any case, in
// place of Money's, which shows where it returns "". An amount without either,
// or of a code that isn't three letters, shows as a plain number:
//
//	table.NewTextColumn(&o.Total).MoneyFunc(func(o *models.Order) string { return o.Currency })
//
// The column takes no Sum, Average or Range, since amounts of several
// currencies don't add up.
func (c *TextColumn) MoneyFunc[M any](currency func(record *M) string) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "MoneyFunc")
	c.cells.currency = textformat.CurrencyOf(currency)
	textformat.Number(&c.formatter)

	return c
}

// Compact shows the number in its short form, as in "1.2K".
func (c *TextColumn) Compact() *TextColumn {
	textformat.Number(&c.formatter).Compact = new(true)

	return c
}

// Tooltip sets the tooltip of every cell.
func (c *TextColumn) Tooltip[T i18n.Words](tooltip T) *TextColumn {
	var key *i18n.Label
	c.tooltip, key = messages.WordsOf(tooltip)
	c.texts.set("tooltip", key)

	return c
}

// Action runs the record action A, one of the resource's RecordActions, on
// a click on the cell, in place of the row's link. The panel fails to boot
// when the resource's rows don't offer A:
//
//	table.NewTextColumn(&p.Title).Action[Publish]()
func (c *TextColumn) Action[A any]() *TextColumn {
	action := reflect.TypeFor[A]()
	for action.Kind() == reflect.Pointer {
		action = action.Elem()
	}
	c.action = action

	return c
}

// WithoutClick leaves the cell out of the row's link, so that a click on
// it, such as to select its text, opens nothing.
func (c *TextColumn) WithoutClick() *TextColumn {
	c.withoutClick = true

	return c
}

// TooltipFunc sets each record's tooltip to what tooltip returns for it, or
// none for "", in place of Tooltip's. The list runs it on the server, for
// each row.
func (c *TextColumn) TooltipFunc[M any](tooltip func(ctx context.Context, record *M) string) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "TooltipFunc")
	c.cells.tooltip = func(ctx context.Context, record any) string { return tooltip(ctx, rows.As[M](record)) }

	return c
}

// Icons sets the icon of each value, as [ValueIcon] gives it: in the value's
// Badge, or before a single value shown as text. It wins over Icon, and a
// later icon of a value replaces the earlier one.
func (c *TextColumn) Icons(icons ...schema.ValueIcon) *TextColumn {
	c.icons = bind.AddIcons(c.icons, icons)

	return c
}

// EnumIcons shows the icon of each of values, such as each constant of an
// enum type, from their Icon method.
func (c *TextColumn) EnumIcons[E schema.Iconed](values ...E) *TextColumn {
	return c.Icons(bind.EnumIcons(values)...)
}

// ColorFunc colors each record's value with the color that color returns
// for it, or none for "", in place of Colors and Color, as for a meetup
// that is full:
//
//	table.NewTextColumn(&m.Seats).ColorFunc(func(m *models.Meetup) schema.Color { ... })
func (c *TextColumn) ColorFunc[M any](color func(record *M) schema.Color) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "ColorFunc")
	c.cells.color = func(record any) schema.Color { return color(rows.As[M](record)) }

	return c
}

// IconFunc shows the icon that icon returns for each record before its
// value, or none for "", in place of Icons and Icon.
func (c *TextColumn) IconFunc[M any](icon func(record *M) schema.Icon) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "IconFunc")
	c.cells.icon = func(record any) schema.Icon { return icon(rows.As[M](record)) }

	return c
}

// DescriptionFunc shows the text that description returns for each record
// below its value, smaller and muted, or none for "", in place of
// Description's column.
func (c *TextColumn) DescriptionFunc[M any](description func(ctx context.Context, record *M) string) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "DescriptionFunc")
	c.cells.description = func(ctx context.Context, record any) string { return description(ctx, rows.As[M](record)) }

	return c
}

// URLToRelated links each record's value, in place of URLFunc's URL, to the
// page of the record that its relationship relates to it, through the
// related model's resource in the panel: its edit page when the policy's
// Update lets the user edit that record, or else its View page when View
// lets them see it, as a row of the resource's list does, or none, as for a
// record outside the resource's query or for a guest. The URL names the record by the resource's route key. The
// relationship must relate one record, and the panel must have a resource
// of the related model, which its boot checks. One query reads the related
// records of a page:
//
//	table.NewTextColumn(&o.Customer.Name).URLToRelated()
func (c *TextColumn) URLToRelated() *TextColumn {
	c.cells.url, c.toRelated = nil, true

	return c
}

// Peek shows more of the related record in a card, which hovering or focusing
// the cell's value opens, and pressing it: the entries of the infolist of its
// model's resource, outside its lazy sections. The card loads as it first
// opens, as that resource's View page would: under its query and its policy's
// View, without which the cell has no card, and with the entries that the
// infolist shows the user. The relationship must relate one record, and the
// related model must have a resource with an infolist, which the panel's boot
// checks. One query reads the related records of a page:
//
//	table.NewTextColumn(&o.Customer.Name).Peek()
func (c *TextColumn) Peek() *TextColumn {
	c.peek = &bind.Peek{}

	return c
}

// PeekFunc is Peek with the entries of the infolist that choose names over
// the related model's probe, in its order:
//
//	table.NewTextColumn(&c.Post.Title).PeekFunc(func(p *models.Post) *entries.Peek {
//		return entries.NewPeek(&p.Title, &p.Status, &p.Author.Name)
//	})
func (c *TextColumn) PeekFunc[M any](choose func(p *M) *entries.Peek) *TextColumn {
	c.peek = bind.PeekFuncOf(func(p *M) bind.PeekBinder { return choose(p) })

	return c
}

// URLFunc links each record's value to the URL that url returns for it, in
// place of the row's link, or to none for "" or a URL that isn't safe to
// follow. The list runs it on the server, for each row. A URL into the
// panel opens as a visit of the panel, and any other in place of it, unless
// OpenURLInNewTab. An error fails the list.
func (c *TextColumn) URLFunc[M any](url func(ctx context.Context, record *M) (string, error)) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "URLFunc")
	c.cells.url, c.toRelated = urlOver(url), false

	return c
}

// OpenURLInNewTab opens the URL of URLFunc or URLToRelated in a new tab.
func (c *TextColumn) OpenURLInNewTab() *TextColumn {
	c.newTab = true

	return c
}

// Default sets the value a cell shows when the record has none.
func (c *TextColumn) Default(value any) *TextColumn {
	c.defaultText = value

	return c
}

func (c *TextColumn) bind(probe *bind.Probe) (bound, error) {
	if err := c.relate(probe); err != nil {
		return bound{}, err
	}
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	field := shown.field
	format, render, formatErr := textformat.Bind(&c.formatter, field.Type, false, "the "+field.Column+" column")
	problems := []error{formatErr}
	for _, icon := range c.icons {
		problems = append(problems, checkValues(field.Column, icon.Value))
	}
	// A clamped column's text wraps up to its lines.
	if c.wrap || format.LineClamp != nil {
		format.Wrap = new(true)
	}
	text := &schema.TextColumn{ColumnBase: base, TextFormat: format, Icons: c.icons}
	// Digits line up at the end.
	if text.Alignment == "" && (format.Numeric != nil || c.kind == kindCount || c.kind == kindSum || c.kind == kindAvg) {
		text.Alignment = schema.AlignmentEnd
	}
	if c.description != nil {
		description, err := probe.Resolve(c.description)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s column's description: %w", field.Column, err))
		} else {
			text.Description = new(description.Column)
		}
	}
	for value, set := range map[**string]string{
		&text.Placeholder: c.placeholder,
		&text.Tooltip:     c.tooltip,
	} {
		if set != "" {
			*value = new(set)
		}
	}
	for value, set := range map[**bool]bool{
		&text.WithoutClick:    c.withoutClick,
		&text.OpenURLInNewTab: c.newTab,
	} {
		if set {
			*value = new(true)
		}
	}
	if c.defaultText != nil {
		encoded, err := json.Marshal(c.defaultText)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s column's default: %w", field.Column, err))
		}
		text.Default = encoded
	}
	if c.action != nil {
		// The resource puts the action's own name in place at boot.
		text.Action = new(names.Kebab(bind.TypeName(c.action)))
	}
	cell, err := c.cells.state(probe, field.Column)
	problems = append(problems, err, c.lazyColumn(text, shown))
	summarizers, summaries, err := c.bindSummaries(field)
	problems = append(problems, err)
	text.Summarizers = summarizers
	badge := format.Badge != nil && *format.Badge
	var link *bind.RelatedLink
	if c.toRelated {
		link, err = c.relatedLink(probe, field.Column)
		problems = append(problems, err)
	}
	var peek *bind.RelatedPeek
	if c.peek != nil {
		peek, err = c.relatedPeek(probe, c.peek, field.Column)
		problems = append(problems, err)
	}
	switch localeMap := isLocaleMap(field.Type); {
	case c.translatable && !localeMap:
		problems = append(problems, fmt.Errorf("the %s column is Translatable, which shows a value of a JSON map of content locales: make its field a db.JSON[any], or drop Translatable", field.Column))
	case c.searchable && localeMap && !c.translatable:
		problems = append(problems, fmt.Errorf("the %s column searches a JSON column, whose text only a translatable column reads: add Translatable", field.Column))
	}
	column := bound{base: &text.ColumnBase, text: true, badge: badge, label: c.shownLabel(), source: shown, builtin: schema.BuiltinColumn{TextColumn: text}, cell: cell, cellIcon: c.cells.icon != nil, currency: c.cells.currency, link: link, peek: peek, action: c.action, summaries: summaries, render: render, labels: textformat.ValueLabels(&c.formatter), translatable: c.translatable}

	return column, errors.Join(problems...)
}

// A translatable column's field: a JSON map of content locales.
func isLocaleMap(t reflect.Type) bool {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t == reflect.TypeFor[db.JSON[any]]()
}

func isText(t reflect.Type) bool {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t.Kind() == reflect.String
}

func isMoment(t reflect.Type) bool {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t == reflect.TypeFor[time.Time]() || t == reflect.TypeFor[date.Date]()
}

func (c *TextColumn) requestTexts() texts {
	own := maps.Clone(c.texts)
	for prop, label := range textformat.Texts(&c.formatter) {
		own.set(prop, label)
	}

	return own
}
