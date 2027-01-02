package entries

import (
	"context"
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/internal/textformat"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

// TextEntry shows a value as text under its label: a column of the record,
// a column of the records that a relationship relates to it, or what a
// function computes from it. It shows a timestamp as a date, a number in
// the viewer's locale and a list's items with the setters of a table's
// TextColumn, such as Badge, Date, Money and Limit.
type TextEntry struct {
	entry[*TextEntry]
	formatter

	iconColor    schema.Color
	iconPosition schema.IconPosition
	icons        []schema.ValueIcon
	withoutWrap  bool
	translatable bool
	// The disk of the HTML's images, or nil to leave their sources as stored.
	attachments *files.Storage
	// What the HTML keeps beside the editor's defaults, or nil for no custom block.
	rules *richtext.Rules
	peek  *bind.Peek
	// The model whose records give the amount its currency, and what gives it.
	currencyOf reflect.Type
	currency   func(record any) string
}

// MoneyFunc shows the number as an amount of the currency that currency
// returns for the record, an ISO 4217 code such as "JPY", as
// table.TextColumn's does:
//
//	entries.NewTextEntry(&o.Total).MoneyFunc(func(o *models.Order) string { return o.Currency })
func (e *TextEntry) MoneyFunc[M any](currency func(record *M) string) *TextEntry {
	e.currencyOf, e.currency = reflect.TypeFor[M](), textformat.CurrencyOf(currency)
	textformat.Number(&e.formatter)

	return e
}

// ColorFunc colors the value with the color that color returns for the
// record, in place of Colors and Color, which show for "", as for an order
// that is overdue:
//
//	entries.NewTextEntry(&o.DueAt).ColorFunc(func(o *models.Order) schema.Color { ... })
func (e *TextEntry) ColorFunc[M any](color func(record *M) schema.Color) *TextEntry {
	e.onRecord.colored(color)

	return e
}

// IconFunc shows the icon that icon returns for the record before the
// value, in place of Icons and Icon, which show for "". An infolist's entry
// alone takes it.
func (e *TextEntry) IconFunc[M any](icon func(record *M) schema.Icon) *TextEntry {
	e.onRecord.iconed(icon)

	return e
}

// Translatable shows a translatable column's value in the page's content
// locale, which a switcher above the infolist picks and the page keeps in
// its address as ?locale=vi. The panel's TranslationDriver reads the value,
// and a value that it fell back to another locale for is marked with that
// locale. The entry's field is a db.JSON[any]:
//
//	entries.NewTextEntry(&p.Summary).Translatable()
//
// The panel fails to boot without content locales or a driver, and when the
// driver doesn't translate the column.
func (e *TextEntry) Translatable() *TextEntry {
	e.translatable = true

	return e
}

// Its own name keeps the embedded setters' type unexported.
type formatter = textformat.Formatter[*TextEntry]

func newTextEntry() *TextEntry {
	e := &TextEntry{}
	textformat.Init(&e.formatter, e)

	return e
}

// NewTextEntry returns an entry of the column of field, a pointer to a field
// of the probe:
//
//	entries.NewTextEntry(&p.Title)
//
// field may point into the record of a relationship to one, one level deep,
// as in entries.NewTextEntry(&p.Author.Name): the entry shows the related
// record's value and is named after both, author__name. The View page loads
// the relationship with the record, so a form holds no such entry.
// [NewRelationshipTextEntry] shows a column of a relationship to several.
func NewTextEntry[V any](field *V) *TextEntry {
	e := newTextEntry()
	e.of(e, e.bindEntry, field)

	return e
}

// NewLoadedTextEntry returns an entry that shows what load reads for the
// record, under name, which also gives the default label: values that another
// service holds, such as a post's page views in an analytics API. load takes
// the key that key gives the record and answers a map from it to its value,
// as table.NewLoadedTextColumn's does, so one function serves both. The View
// page loads it with the record, and a record whose key the map lacks shows
// nothing:
//
//	entries.NewLoadedTextEntry("page_views", func(p *models.Post) int64 { return p.ID }, analytics.PageViews)
func NewLoadedTextEntry[M any, K comparable, V any](name string, key func(record *M) K, load func(ctx context.Context, keys []K) (map[K]V, error)) *TextEntry {
	e := newTextEntry()
	ofLoaded(&e.entry, e, e.bindEntry, name, key, load)

	return e
}

// NewRelatedTextEntry returns an entry of the related value that a plugin's
// field keeps in rows of its own, over field, the pointer to the field of the
// probe that no column holds which the form's field takes too. The record
// that the View page reads holds the value:
//
//	entries.NewRelatedTextEntry(&p.ReorderBelow)
func NewRelatedTextEntry[V any](field *V) *TextEntry {
	e := newTextEntry()
	e.ofRelated(e, e.bindEntry, field)

	return e
}

// NewRelationshipTextEntry returns an entry of the list of the values of
// column, a column of the records that relation, a pointer to the probe's
// field of a relationship to several, relates to the record:
//
//	entries.NewRelationshipTextEntry(&p.Tags, func(t *models.Tag) *string { return &t.Name })
//
// Its name is the relationship's and the column's, tags__name, and the View
// page loads the relationship with the record, so a form holds none. Its
// setters are checked against a list of the column's type. [NewTextEntry]
// shows a column of a relationship to one record.
func NewRelationshipTextEntry[R, V any](relation *[]R, column func(record *R) *V) *TextEntry {
	e := newTextEntry()
	e.ofRelationship(e, e.bindEntry, relation)
	e.relates(bind.RelatedBy(column))

	return e
}

// Peek shows more of a relationship entry's related record in a card, which
// hovering or focusing the value opens, and pressing it: the entries of the
// infolist of its model's resource, outside its lazy sections. The card loads
// as it first opens, as that resource's View page would: under its query and
// its policy's View, without which the entry has no card, and with the entries
// that the infolist shows the user. The relationship must relate one record,
// and the related model must have a resource with an infolist, which the
// panel's boot checks. The entry shows on the View page, so a form holds none:
//
//	entries.NewTextEntry(&o.Customer.Name).Peek()
func (e *TextEntry) Peek() *TextEntry {
	e.peek = &bind.Peek{}

	return e
}

// PeekFunc is Peek with the entries of the infolist that choose names over
// the related model's probe, in its order:
//
//	entries.NewTextEntry(&c.Post.Title).PeekFunc(func(p *models.Post) *entries.Peek {
//		return entries.NewPeek(&p.Title, &p.Status, &p.Author.Name)
//	})
func (e *TextEntry) PeekFunc[M any](choose func(p *M) *Peek) *TextEntry {
	e.peek = bind.PeekFuncOf(func(p *M) bind.PeekBinder { return choose(p) })

	return e
}

func (e *TextEntry) bindPeek(probe *bind.Probe, place bind.EntryPlace, b bound) (*bind.RelatedPeek, error) {
	what := "the " + b.entry.Name + " entry"
	if e.source != sourceRelationship {
		return nil, fmt.Errorf("%s shows no related record that Peek can open: name its column, as in NewTextEntry(&p.Author.Name), or drop Peek", what)
	}
	if !place.Infolist {
		return nil, fmt.Errorf("%s's Peek applies on the View page: put it in the resource's Infolist, or drop Peek", what)
	}

	return e.peek.Bind(probe, *b.relation, what, b.entry.Name)
}

// NewCountTextEntry returns an entry of how many records relation, a
// pointer to the probe's field of a relationship, relates to the record,
// which the View page counts with the record. It is named after the
// relationship and _count, meetups_count, which the model holds in its field
// tagged model:"count", as table.NewCountTextColumn's:
//
//	MeetupsCount *int64 `json:"meetups_count,omitzero" model:"count"`
//
// It counts the records of the related model's resource in the panel, of
// its scope outside its trash, and shows no value to a user whom that
// resource doesn't let list them. An infolist alone holds it.
func NewCountTextEntry[R any](relation *R) *TextEntry {
	e := newTextEntry()
	e.ofAggregate(e, e.bindEntry, relation, "count")

	return e
}

// NewExistsTextEntry returns an entry of whether relation relates any
// record to the record, named after the relationship and _exists, held in
// the field tagged model:"exists=comments", as NewCountTextEntry counts
// them.
func NewExistsTextEntry[R any](relation *R) *TextEntry {
	e := newTextEntry()
	e.ofAggregate(e, e.bindEntry, relation, "exists")

	return e
}

// NewSumTextEntry returns an entry of the sum of column over the records
// that relation relates to the record, 0 when there are none, named after
// the relationship, _sum_ and the column, held in the field tagged
// model:"sum=meetups.price", as NewCountTextEntry counts them.
func NewSumTextEntry[T, R, V any](relation *T, column func(record *R) *V) *TextEntry {
	e := newTextEntry()
	e.ofAggregate(e, e.bindEntry, relation, "sum")
	e.relates(bind.RelatedBy(column))

	return e
}

// NewAvgTextEntry returns an entry of the average of column over the
// records that relation relates to the record, or the placeholder when none
// has a value, named after the relationship, _avg_ and the column, held in
// the field tagged model:"avg=meetups.price", as NewCountTextEntry counts
// them.
func NewAvgTextEntry[T, R, V any](relation *T, column func(record *R) *V) *TextEntry {
	e := newTextEntry()
	e.ofAggregate(e, e.bindEntry, relation, "avg")
	e.relates(bind.RelatedBy(column))

	return e
}

// NewMaxTextEntry returns an entry of the largest value of column over the
// records that relation relates to the record, or the placeholder when none
// has a value, named after the relationship, _max_ and the column, held in
// the field tagged model:"max=meetups.starts_at", as NewCountTextEntry counts
// them.
func NewMaxTextEntry[T, R, V any](relation *T, column func(record *R) *V) *TextEntry {
	e := newTextEntry()
	e.ofAggregate(e, e.bindEntry, relation, "max")
	e.relates(bind.RelatedBy(column))

	return e
}

// NewMinTextEntry returns an entry of the smallest value of column over the
// records that relation relates to the record, or the placeholder when none
// has a value, named after the relationship, _min_ and the column, held in
// the field tagged model:"min=meetups.starts_at", as NewCountTextEntry counts
// them.
func NewMinTextEntry[T, R, V any](relation *T, column func(record *R) *V) *TextEntry {
	e := newTextEntry()
	e.ofAggregate(e, e.bindEntry, relation, "min")
	e.relates(bind.RelatedBy(column))

	return e
}

// NewComputedTextEntry returns an entry named name, which also gives its
// default label, of what state computes from a record of M for the request
// on ctx. Name it apart from the form's fields. Its setters are checked
// against V, as another entry's against its column, so a date's format needs
// a time.Time or a date.Date, and Markdown a string:
//
//	entries.NewComputedTextEntry("words", func(_ context.Context, p *models.Post) int { return wordCount(p.Content) })
func NewComputedTextEntry[M, V any](name string, state func(ctx context.Context, record *M) V) *TextEntry {
	e := newTextEntry()
	ofComputed(&e.entry, e, e.bindEntry, name, state)

	return e
}

// IconColor sets the icon's color.
func (e *TextEntry) IconColor(color schema.Color) *TextEntry {
	e.iconColor = color

	return e
}

// Icons sets the icon of each value, as table.ValueIcon gives it: in the
// value's Badge, or before a single value shown as text. It wins over Icon,
// and a later icon of a value replaces the earlier one.
func (e *TextEntry) Icons(icons ...schema.ValueIcon) *TextEntry {
	e.icons = bind.AddIcons(e.icons, icons)

	return e
}

// EnumIcons shows the icon of each of values, such as each constant of an
// enum type, from their Icon method.
func (e *TextEntry) EnumIcons[E schema.Iconed](values ...E) *TextEntry {
	return e.Icons(bind.EnumIcons(values)...)
}

// IconPosition puts the icon before or after the value.
func (e *TextEntry) IconPosition(position schema.IconPosition) *TextEntry {
	e.iconPosition = position

	return e
}

// CustomBlock shows the custom blocks of block's type in the HTML that HTML
// renders, each by its RenderFunc. Name each block of the form.RichEditor
// that writes the column, since the page leaves out any other:
//
//	entries.NewTextEntry(&p.Content).HTML().CustomBlock(meetupCard)
//
// The panel refuses to boot an entry that sets it without HTML.
func (e *TextEntry) CustomBlock(block richcontent.Block) *TextEntry {
	if e.rules == nil {
		e.rules = &richtext.Rules{}
	}
	e.rules.Blocks = append(e.rules.Blocks, block)

	return e
}

// FileAttachmentsDisk reads the images of the HTML that HTML renders by the
// paths that their data-id holds on the disk named disk, as a
// form.RichEditor's FileAttachmentsDisk stores them, and shows each by its
// URL on the View page. The images of the disk named public have public
// URLs, and any other disk's have signed URLs that last 30 minutes, unless
// FileAttachmentsVisibility says otherwise. The panel refuses to boot an
// entry that sets it without HTML, or that shows a related record's column
// with the images of a private disk.
func (e *TextEntry) FileAttachmentsDisk(disk string) *TextEntry {
	e.attachmentsOf().Disk = disk

	return e
}

// FileAttachmentsVisibility sets whether the URLs of the HTML's images are
// public, or signed URLs that last 30 minutes. An entry with a visibility
// and no FileAttachmentsDisk reads the images from the default disk. The
// panel refuses to boot an entry that sets it without HTML.
func (e *TextEntry) FileAttachmentsVisibility(visibility schema.FileVisibility) *TextEntry {
	e.attachmentsOf().Visibility = visibility

	return e
}

func (e *TextEntry) attachmentsOf() *files.Storage {
	if e.attachments == nil {
		e.attachments = &files.Storage{}
	}

	return e.attachments
}

// WithoutWrap keeps the text on one line, cut at the entry's edge.
func (e *TextEntry) WithoutWrap() *TextEntry {
	e.withoutWrap = true

	return e
}

func (e *TextEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	if err := e.relate(probe); err != nil {
		return schema.Component{}, nil, err
	}
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	format, render, formatErr := textformat.Bind(&e.formatter, b.field, b.field == nil, "the "+b.entry.Name+" entry")
	if e.attachments != nil && !textformat.RendersHTML(&e.formatter) {
		formatErr = errors.Join(formatErr, fmt.Errorf("the %s entry's FileAttachmentsDisk and FileAttachmentsVisibility read the images of HTML, which it doesn't render: add HTML, or drop them", b.entry.Name))
	}
	if e.attachments != nil && e.source == sourceRelationship && !e.attachments.IsPublic() {
		formatErr = errors.Join(formatErr, fmt.Errorf("the %s entry shows images of a private disk, whose links go to those who may view the record that holds them: show a column of the record itself", b.entry.Name))
	}
	if e.rules != nil && !textformat.RendersHTML(&e.formatter) {
		formatErr = errors.Join(formatErr, fmt.Errorf("the %s entry's CustomBlock shows a block of HTML, which it doesn't render: add HTML, or drop it", b.entry.Name))
	}
	if e.peek != nil {
		var peekErr error
		b.entry.Peek, peekErr = e.bindPeek(probe, place, b)
		formatErr = errors.Join(formatErr, peekErr)
	}
	if e.currency != nil {
		b.entry.Currency = e.currency
		if e.currencyOf != probe.Type() {
			formatErr = errors.Join(formatErr, fmt.Errorf("the %s entry's MoneyFunc takes a *%s, but it shows the records of %s: write it over *%s", b.entry.Name, e.currencyOf.Name(), probe.Model(), probe.Model()))
		}
	}
	b.entry.HTML, b.entry.RendersHTML = textformat.RendersHTML(&e.formatter), render != nil
	if e.withoutWrap {
		format.Wrap = new(false)
	}
	if e.translatable {
		b.entry.Translatable = true
		if !bind.IsLocaleMap(b.field) {
			formatErr = errors.Join(formatErr, fmt.Errorf("the %s entry is Translatable, which shows a value of a JSON map of content locales: make its field a db.JSON[any], or drop Translatable", b.entry.Name))
		}
	}
	text := schema.TextEntry{EntryBase: b.base, TextFormat: format, IconColor: e.iconColor, IconPosition: e.iconPosition, Icons: e.icons}
	if render != nil {
		state := b.entry.State
		b.entry.State = func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
			value, err := state(ctx, record, attributes)
			if err != nil {
				return nil, err
			}
			source, ok := textOf(value)
			if !ok {
				return nil, nil
			}
			if e.rules != nil {
				source = richtext.SanitizeHTML(source, e.rules)
			} else {
				source = render(source)
			}
			if e.attachments != nil {
				source, err = attached(ctx, *e.attachments, source)
			}
			if err != nil || e.rules == nil {
				return source, err
			}
			return richtext.ReplaceNodes(ctx, source, e.rules, richtext.MergeTagValues{})
		}
	}

	for prop, label := range textformat.Texts(&e.formatter) {
		e.setText(prop, label)
	}
	component, props, err := e.finish(probe, b, schema.BuiltinComponent{TextEntry: &text}, joinErrors([]error{err, formatErr}))

	return component, withLabels(props, format.Labels, textformat.ValueLabels(&e.formatter)), err
}

func attached(ctx context.Context, storage files.Storage, content string) (string, error) {
	shown, err := storage.IsShown(ctx)
	if err != nil {
		return "", err
	}
	if !shown {
		return richtext.WithoutAttachments(content), nil
	}
	// Its public images are at URLs that anyone opens.
	if !storage.IsPublic() && storage.IsPath(ctx) {
		return content, nil
	}

	return richtext.ShowAttachments(content, func(path string) (string, error) { return storage.URL(ctx, path) })
}
