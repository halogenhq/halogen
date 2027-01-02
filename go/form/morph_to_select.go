package form

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// MorphToSelect chooses the record of a morph-to relationship, which is one
// of several models: the user picks its type, then searches that type's
// records. It writes the relationship's two columns together.
type MorphToSelect struct {
	layout[*MorphToSelect]

	relation any
	types    []*MorphToSelectType
	label    string
	labelKey *i18n.Label
	// As [field] holds them.
	helperText, helperTextHTML       string
	helperTextKey, helperTextHTMLKey *i18n.Label
	hint, hintHTML                   string
	hintKey, hintHTMLKey             *i18n.Label
	kind, record                     *Select
}

// NewMorphToSelect returns a select of the record of relation, a pointer to
// the probe's field of a morph-to relationship, among those of types, in
// order:
//
//	form.NewMorphToSelect(&i.Lead,
//		form.NewMorphToSelectType[models.Post]("title"),
//		form.NewMorphToSelectType[models.Meetup]("title").Label("Event"),
//	)
//
// Each type's options come from its model's resource in the panel, within
// that resource's scope, for a user whom it lets list its records, as those
// of [Select.Relationship] do, and the panel fails to boot without one. A
// write may only choose one of those options, or keep the type and the key
// that the record holds. A relationship of nullable columns takes both or
// neither, and any other requires a record.
func NewMorphToSelect[I any](relation *I, types ...*MorphToSelectType) *MorphToSelect {
	m := &MorphToSelect{relation: relation, types: types, kind: &Select{}, record: &Select{searchable: true}}
	m.self, m.site = m, callsite.Here()
	m.kind.field, m.record.field = newField(m.kind, nil), newField(m.record, nil)
	m.record.ColumnSpan(2)

	return m
}

func (m *MorphToSelect) selects() []*Select {
	return []*Select{m.kind, m.record}
}

// Label sets the label of the relationship, which names its two selects
// together and the search of its records, in place of the one that its name
// gives, "Lead" for a Lead.
func (m *MorphToSelect) Label[T i18n.Words](label T) *MorphToSelect {
	m.label, m.labelKey = messages.WordsOf(label)

	return m
}

// Placeholder sets the text shown in the empty search of the records.
func (m *MorphToSelect) Placeholder[T i18n.Words](placeholder T) *MorphToSelect {
	m.record.Placeholder(placeholder)

	return m
}

// HelperText sets the help shown below the two selects, as words or as
// form.Markdown.
func (m *MorphToSelect) HelperText[T interface{ TextOrMarkdown | i18n.Label }](text T) *MorphToSelect {
	m.helperText, m.helperTextHTML, m.helperTextKey, m.helperTextHTMLKey = labelledTextOf(text)

	return m
}

// Hint sets a short note beside the label, as words or as form.Markdown.
func (m *MorphToSelect) Hint[T interface{ TextOrMarkdown | i18n.Label }](hint T) *MorphToSelect {
	m.hint, m.hintHTML, m.hintKey, m.hintHTMLKey = labelledTextOf(hint)

	return m
}

// Required requires a record on every page the relationship is on.
func (m *MorphToSelect) Required() *MorphToSelect {
	for _, s := range m.selects() {
		s.Required()
	}

	return m
}

// RequiredOn requires a record on the pages of operations alone.
func (m *MorphToSelect) RequiredOn(operations ...schema.Operation) *MorphToSelect {
	for _, s := range m.selects() {
		s.RequiredOn(operations...)
	}

	return m
}

// RequiredWhen requires a record while expression holds over the form's
// values, in the browser and on the server.
func (m *MorphToSelect) RequiredWhen(expression *Expression) *MorphToSelect {
	for _, s := range m.selects() {
		s.RequiredWhen(expression)
	}

	return m
}

// ReadOnly shows the record without letting the user change it: the panel
// neither validates nor writes it.
func (m *MorphToSelect) ReadOnly() *MorphToSelect {
	for _, s := range m.selects() {
		s.ReadOnly()
	}

	return m
}

// EditableFor lets only the users whom ability allows change the
// relationship, a policy's function without a record. Any other user sees
// its record read-only, and the panel neither validates nor writes it.
func (m *MorphToSelect) EditableFor[U any, A ~func() auth.Ability[U]](ability A) *MorphToSelect {
	for _, s := range m.selects() {
		s.EditableFor(ability)
	}

	return m
}

// DisabledOn shows the selects disabled on the pages of operations, where
// the panel neither validates nor writes them.
func (m *MorphToSelect) DisabledOn(operations ...schema.Operation) *MorphToSelect {
	for _, s := range m.selects() {
		s.DisabledOn(operations...)
	}

	return m
}

// DisabledWhen disables the selects while expression holds over the form's
// values, so that they submit nothing.
func (m *MorphToSelect) DisabledWhen(expression *Expression) *MorphToSelect {
	for _, s := range m.selects() {
		s.DisabledWhen(expression)
	}

	return m
}

func (m *MorphToSelect) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	relation, err := probe.Relation(m.relation)
	if err != nil {
		return schema.Component{}, nil, err
	}
	if relation.Kind != "morph_to" {
		return schema.Component{}, nil, fmt.Errorf("the %s relationship is a %s, which relates records of one model, not a morph_to: choose one with a Select's Relationship", relation.Name, relation.Kind)
	}
	kind, hasKind := probe.Column(relation.Name + "_type")
	key, hasKey := probe.Column(relation.Name + "_id")
	if !hasKind || !hasKey {
		return schema.Component{}, nil, fmt.Errorf("the %s relationship reads the columns %s_type and %s_id, which %s lacks", relation.Name, relation.Name, relation.Name, probe.Model())
	}
	m.kind.column = func(*bind.Probe) (bind.Field, error) { return kind, nil }
	m.record.column = func(*bind.Probe) (bind.Field, error) { return key, nil }
	morph, options, keys, err := m.morph(probe, relation, kind, key)
	if err != nil {
		return schema.Component{}, nil, err
	}
	// The type select's options are the declared types, which a save may only choose among.
	m.kind.options, m.kind.optionKeys, m.kind.fixed, m.record.morph = options, keys, true, morph
	nullable := isNullable(kind.Type) && isNullable(key.Type)
	if !nullable {
		m.Required()
	}
	label, labelKey := m.label, m.labelKey
	if label == "" {
		label, labelKey = bind.Field{Column: relation.Name}.Label(), new(i18n.AttributeLabel(relation.Name))
	}
	m.record.label, m.record.labelKey = label, labelKey

	what := fmt.Sprintf("the %s relationship's select", relation.Name)
	shown, err := m.visibility(probe, outer, what)
	children, inputs, childErr := bindChildren(probe, shown, []Component{m.kind, m.record})
	if err := errors.Join(err, childErr); err != nil {
		return schema.Component{}, nil, err
	}
	if nullable {
		for i, input := range inputs {
			other := inputs[1-i]
			inputs[i].Rules = append(slices.Clone(input.Rules), requiredWith{other: other.Field.Column, label: other.AttributeIn})
		}
	}
	group := &schema.FusedGroup{
		Visibility:  shown.schema(),
		Children:    children,
		ColumnOrder: m.columnOrder,
		ColumnSpan:  m.columnSpan,
		ColumnStart: m.columnStart,
		// The record takes two thirds of the row.
		Columns: new(grid.Columns(3)),
		Label:   label,
	}
	for to, text := range map[**string]string{&group.HelperText: m.helperText, &group.HelperTextHTML: m.helperTextHTML, &group.Hint: m.hint, &group.HintHTML: m.hintHTML} {
		if text != "" {
			*to = new(text)
		}
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{FusedGroup: group})
	m.markTexts(&component, outer, labelKey)

	return component, inputs, err
}

// markTexts has each request read the texts in its locale.
func (m *MorphToSelect) markTexts(component *schema.Component, outer visibility, labelKey *i18n.Label) {
	texts := map[string]*i18n.Label{"label": labelKey, "helperText": m.helperTextKey, "hint": m.hintKey}
	markdowns := map[string]*i18n.Label{"helperTextHtml": m.helperTextHTMLKey, "hintHtml": m.hintHTMLKey}
	maps.DeleteFunc(texts, func(_ string, label *i18n.Label) bool { return label == nil })
	maps.DeleteFunc(markdowns, func(_ string, label *i18n.Label) bool { return label == nil })
	if len(texts) == 0 && len(markdowns) == 0 {
		return
	}
	outer.adjusting.mark(component, bind.Adjustment{Props: func(ctx context.Context) (map[string]any, error) {
		props := map[string]any{}
		for prop, label := range texts {
			props[prop] = label.Message(ctx)
		}
		for prop, label := range markdowns {
			props[prop] = markdown.HTML(label.Message(ctx))
		}

		return props, nil
	}})
}

func (m *MorphToSelect) morph(probe *bind.Probe, relation bind.Relation, kind, key bind.Field) (*bind.Morph, []schema.SelectOption, messages.Labels, error) {
	morph := &bind.Morph{Kind: kind}
	var options []schema.SelectOption
	var keys messages.Labels
	var problems []error
	if len(m.types) == 0 {
		problems = append(problems, fmt.Errorf("the %s relationship's select offers no type of record: give it a NewMorphToSelectType for each model", relation.Name))
	}
	for _, t := range m.types {
		of, err := t.bind(probe, relation, key)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s relationship's select: %w", relation.Name, err))
			continue
		}
		if slices.ContainsFunc(morph.Types, func(other bind.MorphType) bool { return other.Name == of.Name }) {
			problems = append(problems, fmt.Errorf("the %s relationship's select has two types named %s", relation.Name, of.Name))
			continue
		}
		option := keys.Option(of.Name, i18n.AttributeLabel(of.Name))
		if t.label != nil {
			option = keys.Option(of.Name, *t.label)
		}
		morph.Types, options = append(morph.Types, of), append(options, option)
	}

	return morph, options, keys, errors.Join(problems...)
}

// MorphToSelectType is a model that a [MorphToSelect] offers the records of,
// which the user picks by its label before they search its records.
type MorphToSelectType struct {
	name        string
	label       *i18n.Label
	titleColumn string
	related     rows.Model
	// How its records are offered, which a relationship select's setters build.
	options Select
	modals  bind.SelectModals
}

// NewMorphToSelectType returns the type of the records of R, each shown by
// its column that title returns, which the search looks in:
//
//	form.NewMorphToSelectType(func(p *models.Post) *string { return &p.Title })
//
// Its label is R's morph name, as in "Blog post" for blog_post, unless Label
// sets another.
func NewMorphToSelectType[R, V any](title func(record *R) *V) *MorphToSelectType {
	column, err := bind.ColumnBy(title)
	t := &MorphToSelectType{name: model.MorphName[R](), titleColumn: column, related: rows.ModelOf[R]()}
	if err != nil {
		t.options.problems = append(t.options.problems, err)
	}

	return t
}

// Label sets the label that the user picks the type by.
func (t *MorphToSelectType) Label[T i18n.Words](label T) *MorphToSelectType {
	t.label = new(i18n.LabelOf(label))

	return t
}

// Scope keeps the records that the type offers, and that a write may choose,
// to those that scope keeps, as [Select.Scope] does.
func (t *MorphToSelectType) Scope[R any](scope func(query *model.Builder[R]) *model.Builder[R]) *MorphToSelectType {
	t.options.Scope(scope)

	return t
}

// QueryFunc narrows the records as Scope does, for the request on ctx and
// its user, as [Select.QueryFunc] does.
func (t *MorphToSelectType) QueryFunc[R any, U any](narrow func(ctx context.Context, query *model.Builder[R], user *U) (*model.Builder[R], error)) *MorphToSelectType {
	t.options.QueryFunc(narrow)

	return t
}

// SearchableColumns searches the model's columns that columns returns
// pointers to as the user types, in place of the title column, as
// [Select.SearchableColumns] does.
func (t *MorphToSelectType) SearchableColumns[R any](columns func(record *R) []any) *MorphToSelectType {
	t.options.SearchableColumns(columns)

	return t
}

// OptionLabelFunc labels each option with what label gives from its record,
// in place of its title.
func (t *MorphToSelectType) OptionLabelFunc[R any](label func(ctx context.Context, record *R) string) *MorphToSelectType {
	t.options.OptionLabelFunc(label)

	return t
}

// OptionDescriptionFunc shows a line under each option's label, which
// describe gives from its record.
func (t *MorphToSelectType) OptionDescriptionFunc[R any](describe func(ctx context.Context, record *R) string) *MorphToSelectType {
	t.options.OptionDescriptionFunc(describe)

	return t
}

// OptionImageFunc shows an image before each option's label, whose URL image
// gives from its record.
func (t *MorphToSelectType) OptionImageFunc[R any](image func(record *R) string) *MorphToSelectType {
	t.options.OptionImageFunc(image)

	return t
}

// OptionsLimit loads at most limit options at a time, rather than 50.
func (t *MorphToSelectType) OptionsLimit(limit int) *MorphToSelectType {
	t.options.OptionsLimit(limit)

	return t
}

// CreateOptionForm lets the user create a record of the type in a modal
// while the type is chosen, through its resource's form, which the resource's
// policy authorizes and its writes save, and choose it, as
// [Select.CreateOptionForm] does.
func (t *MorphToSelectType) CreateOptionForm() *MorphToSelectType {
	t.modals.CreateOptionForm = true

	return t
}

// EditOptionForm lets the user edit the chosen record of the type in a
// modal, as [Select.EditOptionForm] does.
func (t *MorphToSelectType) EditOptionForm() *MorphToSelectType {
	t.modals.EditOptionForm = true

	return t
}

// TableSelect lets the user choose a record of the type from its resource's
// table in a modal, with its search, sort, filters and tabs, as
// [Select.TableSelect] does.
func (t *MorphToSelectType) TableSelect() *MorphToSelectType {
	t.modals.TableSelect = true

	return t
}

func (t *MorphToSelectType) bind(probe *bind.Probe, relation bind.Relation, key bind.Field) (bind.MorphType, error) {
	if err := errors.Join(t.options.problems...); err != nil {
		return bind.MorphType{}, err
	}
	of := t.related.Type()
	if !reflect.PointerTo(of).Implements(relation.Related) {
		return bind.MorphType{}, fmt.Errorf("%s isn't a %s, which the relationship holds: give it the methods of the interface, and list it in laravel.Options.Morphs", of, relation.Related)
	}
	own, err := model.KeyField(of)
	if err != nil {
		return bind.MorphType{}, err
	}
	if valueType(key.Type) != own.Type {
		return bind.MorphType{}, fmt.Errorf("the %s column, of type %s, can't hold the key of %s, a %s", key.Column, key.Type, of, own.Type)
	}
	choices, err := t.options.choices(probe, t.related, t.titleColumn)
	if err != nil {
		return bind.MorphType{}, err
	}
	records, err := bind.NewRecords(choices)
	if err != nil {
		return bind.MorphType{}, err
	}

	return bind.MorphType{Name: t.name, Related: of, Records: records, NarrowsFor: t.options.narrowed.User(), Modals: t.modals}, nil
}
