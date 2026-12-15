package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/auth"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// operations are the pages a form is on.
var operations = []schema.Operation{schema.OperationCreate, schema.OperationEdit, schema.OperationView}

// field is what every field shares: the column it writes, its label, the
// pages it shows and requires a value on, its place in the grid, its
// conditions and its rules. A field type embeds it over itself, F, which
// each setter returns so that the field's own setters chain after it.
type field[F any] struct {
	self F
	ptr  any
	// column, when set, resolves the field's column in place of ptr, as a
	// relationship's field does.
	column func(probe *bind.Probe) (bind.Field, error)

	label               string
	labelKey            *i18n.Label
	required            bool
	requiredOn          []schema.Operation
	disabled            bool
	disabledOn          []schema.Operation
	hiddenOn            []schema.Operation
	visibleOn           []schema.Operation
	readOnly            bool
	placeholder         string
	placeholderKey      *i18n.Label
	helperText          string
	helperTextHTML      string
	helperTextKey       *i18n.Label
	hint                string
	hintHTML            string
	hintKey             *i18n.Label
	hintIcon            schema.Icon
	hintColor           schema.Color
	hintIconTooltip     string
	hintIconTooltipKey  *i18n.Label
	hiddenLabel         bool
	inlineLabel         bool
	withoutRequiredMark bool
	autofocus           bool
	columnSpan          *schema.Responsive[schema.ColumnSpan]
	columnStart         *schema.Responsive[int]
	columnOrder         *schema.Responsive[int]
	visibleWhen         *Expression
	hiddenWhen          *Expression
	requiredWhen        *Expression
	disabledWhen        *Expression
	dehydratedWhenHide  bool
	deriveFrom          *derivation
	defaultValue        any
	hasDefault          bool
	defaultFunc         func(ctx context.Context) (any, error)
	defaultType         reflect.Type
	// defaultWire, when set, is the type that the field's value binds to in
	// place of its column's, such as the list of tags that a text column
	// stores joined, which its default is a value of.
	defaultWire       reflect.Type
	unique            bool
	distinct          bool
	uniqueWhere       any
	rules             []validation.Rule
	columnRules       []func(probe *bind.Probe) (validation.Rule, error)
	attribute         *i18n.Label
	messages          map[string]i18n.Label
	visibleFor        func(ctx context.Context) (bool, error)
	editableFor       func(ctx context.Context) (bool, error)
	presentation      presentation
	actions           fieldActions
	live              live
	afterStateUpdated func(ctx context.Context, state *State) error
	hooks             stateHooks
	problems          []error
	// needsValue is whether the column takes no empty value, as a number
	// that isn't a pointer, so that a page that writes the field without a
	// default requires it.
	needsValue bool
}

func newField[F any](self F, ptr any) field[F] {
	return field[F]{self: self, ptr: ptr}
}

// Label sets the field's label in place of the one its column's name gives,
// "Created at" for created_at: words, or a catalog's label, which reads in
// the request's locale:
//
//	form.NewTextInput(&p.Title).Label(portal.Label(PortalTitle))
func (f *field[F]) Label[T i18n.Words](label T) F {
	f.label, f.labelKey = wordsOf(label)

	return f.self
}

// Required requires a value on every page the field is on.
func (f *field[F]) Required() F {
	f.required = true

	return f.self
}

// RequiredOn requires a value on the pages of operations alone, such as a
// password that the edit page may leave as it is:
//
//	form.NewTextInput(&u.Password).Password().RequiredOn(schema.OperationCreate)
func (f *field[F]) RequiredOn(operations ...schema.Operation) F {
	f.requiredOn = appendNew(f.requiredOn, operations...)

	return f.self
}

// RequiredWhen requires a value while expression holds over the form's
// values, in the browser and on the server. It replaces the expressions that
// RequiredIf and the like gave the field before it.
func (f *field[F]) RequiredWhen(expression *Expression) F {
	f.requiredWhen = expression

	return f.self
}

// addRequiredWhen requires a value while expression holds too, besides while
// the field's RequiredWhen does.
func (f *field[F]) addRequiredWhen(expression *Expression) F {
	if f.requiredWhen == nil {
		f.requiredWhen = expression
	} else {
		f.requiredWhen = f.requiredWhen.Or(expression)
	}

	return f.self
}

// Disabled shows the field without letting the user change it, and the
// panel never writes it, whatever value a request carries for it.
func (f *field[F]) Disabled() F {
	f.disabled = true

	return f.self
}

// DisabledOn disables the field on the pages of operations alone.
func (f *field[F]) DisabledOn(operations ...schema.Operation) F {
	f.disabledOn = appendNew(f.disabledOn, operations...)

	return f.self
}

// DisabledWhen disables the field while expression holds over the form's
// values. A disabled field submits nothing.
func (f *field[F]) DisabledWhen(expression *Expression) F {
	f.disabledWhen = expression

	return f.self
}

// HiddenOn hides the field on the pages of operations, where the panel never
// writes it.
func (f *field[F]) HiddenOn(operations ...schema.Operation) F {
	f.hiddenOn = appendNew(f.hiddenOn, operations...)

	return f.self
}

// VisibleOn shows the field on the pages of operations alone, and hides it
// on the others, as HiddenOn does. Each call adds to the earlier ones.
func (f *field[F]) VisibleOn(operations ...schema.Operation) F {
	f.visibleOn = appendNew(f.visibleOn, operations...)

	return f.self
}

// HiddenWhen hides the field while expression holds over the form's values.
// A hidden field submits nothing, unless it is DehydratedWhenHidden.
func (f *field[F]) HiddenWhen(expression *Expression) F {
	f.hiddenWhen = expression

	return f.self
}

// VisibleWhen shows the field only while expression holds over the form's
// values, such as a publish date while the post is published:
//
//	form.NewDateTimePicker(&p.PublishedAt).VisibleWhen(form.Field(&p.Published).IsTrue())
func (f *field[F]) VisibleWhen(expression *Expression) F {
	f.visibleWhen = expression

	return f.self
}

// DehydratedWhenHidden keeps the field's value while a condition hides it:
// the form submits it, and the panel validates and writes it, as it does a
// shown field's.
func (f *field[F]) DehydratedWhenHidden() F {
	f.dehydratedWhenHide = true

	return f.self
}

// ReadOnly shows the field's value without letting the user change it. Like
// a disabled field, it submits nothing, and the panel never writes it.
func (f *field[F]) ReadOnly() F {
	f.readOnly = true

	return f.self
}

// VisibleFor shows the field only to the users whom ability allows, a
// policy's function without a record, which the panel asks when it builds a
// page and again when it validates. For any other user the pages leave the
// field and its value out, and the panel neither validates nor writes it:
//
//	form.NewTextInput(&p.Fee).VisibleFor(policies.ViewFee)
func (f *field[F]) VisibleFor[U any](ability func() auth.Ability[U]) F {
	f.visibleFor = allows(ability)

	return f.self
}

// EditableFor lets only the users whom ability allows change the field, as
// VisibleFor lets them see it. Any other user sees it read-only, and the
// panel neither validates nor writes it.
func (f *field[F]) EditableFor[U any](ability func() auth.Ability[U]) F {
	f.editableFor = allows(ability)

	return f.self
}

// Placeholder sets the text that the empty field shows: words, or a
// catalog's label, which reads in the request's locale.
func (f *field[F]) Placeholder[T i18n.Words](placeholder T) F {
	f.placeholder, f.placeholderKey = wordsOf(placeholder)

	return f.self
}

// HelperText sets the text below the field that says what it holds, as
// words, as form.Markdown, or as a catalog's label, which reads in the
// request's locale:
//
//	form.NewTextInput(&p.Title).HelperText(form.Markdown("Read [the style guide](https://theforge.test/style)."))
func (f *field[F]) HelperText[T interface{ TextOrMarkdown | i18n.Label }](text T) F {
	f.helperText, f.helperTextHTML, f.helperTextKey = labelledTextOf(text)

	return f.self
}

// Hint sets a short note beside the label, as words, as form.Markdown, or as
// a catalog's label, which reads in the request's locale.
func (f *field[F]) Hint[T interface{ TextOrMarkdown | i18n.Label }](hint T) F {
	f.hint, f.hintHTML, f.hintKey = labelledTextOf(hint)

	return f.self
}

// HintIcon sets the icon beside the hint, such as "info".
func (f *field[F]) HintIcon(icon schema.Icon) F {
	f.hintIcon = icon

	return f.self
}

// HintIconTooltip sets the tooltip of the hint's icon, which then shows as a
// button that the keyboard reaches: words, or a catalog's label.
func (f *field[F]) HintIconTooltip[T i18n.Words](tooltip T) F {
	f.hintIconTooltip, f.hintIconTooltipKey = wordsOf(tooltip)

	return f.self
}

// HintColor sets the color of the hint and its icon.
func (f *field[F]) HintColor(color schema.Color) F {
	f.hintColor = color

	return f.self
}

// HiddenLabel reads the label out to screen readers alone.
func (f *field[F]) HiddenLabel() F {
	f.hiddenLabel = true

	return f.self
}

// InlineLabel puts the label beside the input rather than above it, from the
// sm container size up.
func (f *field[F]) InlineLabel() F {
	f.inlineLabel = true

	return f.self
}

// WithoutRequiredMark leaves out the mark that a required field's label
// shows.
func (f *field[F]) WithoutRequiredMark() F {
	f.withoutRequiredMark = true

	return f.self
}

// Autofocus focuses the field when the page opens.
func (f *field[F]) Autofocus() F {
	f.autofocus = true

	return f.self
}

// ColumnSpan spans columns of the form's grid, from 1 to 255.
func (f *field[F]) ColumnSpan(columns int) F {
	f.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))}

	return f.self
}

// ColumnSpanFull spans every column of the form's grid.
func (f *field[F]) ColumnSpanFull() F {
	f.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}

	return f.self
}

// ResponsiveColumnSpan spans columns of the form's grid by the container's
// size, as ColumnSpan does at every size:
//
//	field.ResponsiveColumnSpan(schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSizeLG, schema.NewColumnSpan(2)))
func (f *field[F]) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) F {
	f.columnSpan = &span

	return f.self
}

// ColumnStart starts the field at a column of the form's grid, which may
// follow the container's size:
//
//	field.ColumnStart(schema.NewResponsive(1).From(schema.ContainerSizeXL, 2))
func (f *field[F]) ColumnStart(start schema.Responsive[int]) F {
	f.columnStart = new(grid.Counts(start))

	return f.self
}

// ColumnOrder sets where the field sits in the grid's order: before the
// others below zero, after them above it.
func (f *field[F]) ColumnOrder(order schema.Responsive[int]) F {
	f.columnOrder = &order

	return f.self
}

// DeriveFrom fills the field from the value of other, a pointer to another
// field of the probe, as the user types it, until the user edits this one,
// as derive turns it, such as a slug from a title:
//
//	form.NewTextInput(&p.Slug).DeriveFrom(&p.Title, schema.DeriveTransformSlug)
func (f *field[F]) DeriveFrom[V any](other *V, derive schema.DeriveTransform) F {
	f.deriveFrom = &derivation{fields: []any{other}, transform: derive}

	return f.self
}

// DeriveFromTemplate fills the field from template, whose {} take the values
// of fields in order, as the user types them, until the user edits this one.
// {{ and }} write a brace:
//
//	form.NewTextInput(&p.Keywords).DeriveFromTemplate("{} | {}", &p.Title, &p.Category)
func (f *field[F]) DeriveFromTemplate(template string, fields ...any) F {
	f.deriveFrom = &derivation{fields: fields, template: template, isTemplate: true}

	return f.self
}

// Unique requires a value that no other record of the model holds, leaving
// out the record that the edit page updates.
func (f *field[F]) Unique() F {
	f.unique = true

	return f.self
}

// Distinct requires a value that no other item of the repeater or builder
// holding the field has, such as a speaker's GitHub handle. The error marks
// the later of two items alike. A toggle or checkbox may be on in one item at
// most, and each option of a multiple choice may be chosen in one item at
// most. Blank values don't count.
func (f *field[F]) Distinct() F {
	f.distinct = true

	return f.self
}

// Rules adds Laravel for Go's validation rules, which run on the value that
// the request sends for the field after the field's own:
//
//	form.NewTextInput(&p.SKU).Rules(rule.AlphaDash)
func (f *field[F]) Rules(rules ...validation.Rule) F {
	f.rules = append(f.rules, rules...)

	return f.self
}

// setDefault sets the value the create page starts with, which must be a
// value of the field's column.
func (f *field[F]) setDefault(value any) {
	f.defaultValue, f.hasDefault = value, true
}

// defaultUnlessSet sets value, the empty value of a list or a map, as the
// default of a field that sets neither a Default nor a DefaultFunc.
func (f *field[F]) defaultUnlessSet(value any) {
	if !f.hasDefault && f.defaultFunc == nil {
		f.setDefault(value)
	}
}

// DefaultFunc sets the value that the create page starts with to what fill
// returns for the request, such as one worked out for the user on ctx,
// which a create also writes when the request leaves the field out. Its
// type must be one that the field's column takes:
//
//	form.NewDateTimePicker(&i.SendsAt).DefaultFunc(func(ctx context.Context) (time.Time, error) {
//		return nextMondayMorning(), nil
//	})
func (f *field[F]) DefaultFunc[V any](fill func(ctx context.Context) (V, error)) F {
	f.defaultFunc = func(ctx context.Context) (any, error) { return fill(ctx) }
	f.defaultType = reflect.TypeFor[V]()

	return f.self
}

// resolved is a field once its column is known: what its schema and its
// input share.
type resolved struct {
	field bind.Field
	base  schema.FieldBase
	input bind.Input
}

// resolve resolves the field's column over probe and returns its base
// schema and its input, with the rules of the field's own type before the
// shared ones.
func (f *field[F]) resolve(probe *bind.Probe, own ...validation.Rule) (resolved, error) {
	column, err := f.columnOf(probe)
	if err != nil {
		return resolved{}, err
	}
	problems := slices.Clone(f.problems)
	label := f.label
	if label == "" {
		label = column.Label()
	}
	hiddenOn := f.hiddenOnAll()
	requiredOn := slices.Clone(f.requiredOn)
	if f.required {
		requiredOn = operations
	}
	if f.needsValue && !f.hasDefault && f.defaultFunc == nil {
		for _, operation := range operations {
			if !slices.Contains(hiddenOn, operation) && !slices.Contains(f.disabledOn, operation) && !f.disabled && !f.readOnly {
				requiredOn = appendNew(requiredOn, operation)
			}
		}
	}
	required := !slices.ContainsFunc(operations, func(operation schema.Operation) bool {
		return !slices.Contains(requiredOn, operation)
	})
	disabled := f.disabled || !slices.ContainsFunc(operations, func(operation schema.Operation) bool {
		return !slices.Contains(f.disabledOn, operation)
	})
	base := schema.FieldBase{
		Name:        column.Column,
		Label:       label,
		Required:    required,
		HiddenOn:    hiddenOn,
		ColumnSpan:  f.columnSpan,
		ColumnStart: f.columnStart,
		ColumnOrder: f.columnOrder,
		HintIcon:    f.hintIcon,
		HintColor:   f.hintColor,
	}
	if !required {
		base.RequiredOn = requiredOn
	}
	if disabled {
		base.Disabled = new(true)
	} else {
		base.DisabledOn = f.disabledOn
	}
	for value, set := range map[**bool]bool{
		&base.ReadOnly:             f.readOnly,
		&base.HiddenLabel:          f.hiddenLabel,
		&base.InlineLabel:          f.inlineLabel,
		&base.WithoutRequiredMark:  f.withoutRequiredMark,
		&base.Autofocus:            f.autofocus,
		&base.DehydratedWhenHidden: f.dehydratedWhenHide,
		&base.VisibleTo:            f.visibleFor != nil,
	} {
		if set {
			*value = new(true)
		}
	}
	for value, text := range map[**string]string{
		&base.Placeholder:     f.placeholder,
		&base.HelperText:      f.helperText,
		&base.HelperTextHTML:  f.helperTextHTML,
		&base.Hint:            f.hint,
		&base.HintHTML:        f.hintHTML,
		&base.HintIconTooltip: f.hintIconTooltip,
	} {
		if text != "" {
			*value = new(text)
		}
	}
	var conditions bind.Conditions
	for _, condition := range []struct {
		expression *Expression
		into       **schema.Expr
		kept       **schema.Expr
	}{
		{f.visibleWhen, &base.VisibleWhen, &conditions.VisibleWhen},
		{f.hiddenWhen, &base.HiddenWhen, &conditions.HiddenWhen},
		{f.requiredWhen, &base.RequiredWhen, &conditions.RequiredWhen},
		{f.disabledWhen, &base.DisabledWhen, &conditions.DisabledWhen},
	} {
		if condition.expression == nil {
			continue
		}
		expr, err := condition.expression.resolve(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("%s's condition: %w", column.Column, err))
			continue
		}
		*condition.into, *condition.kept = &expr, &expr
	}
	conditions.DehydratedWhenHidden = f.dehydratedWhenHide
	if f.deriveFrom != nil {
		derived, err := f.deriveFrom.resolve(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("%s derives its value: %w", column.Column, err))
		}
		base.DeriveFrom = derived
	}
	if f.hasDefault {
		value, err := defaultOf(column, f.defaultWire, f.defaultValue)
		if err != nil {
			problems = append(problems, err)
		}
		base.Default = value
	}
	var defaultFunc func(ctx context.Context) (jsontext.Value, error)
	if f.defaultFunc != nil {
		takes := column.Type
		if f.defaultWire != nil {
			takes = f.defaultWire
		}
		switch {
		case f.hasDefault:
			problems = append(problems, fmt.Errorf("the %s field has a Default and a DefaultFunc: keep one", column.Column))
		case !f.defaultType.AssignableTo(takes) && !f.defaultType.AssignableTo(valueType(takes)):
			problems = append(problems, fmt.Errorf("the default of the %s field is of type %s, which isn't a value of its column, of type %s", column.Column, f.defaultType, takes))
		}
		defaultFunc = func(ctx context.Context) (jsontext.Value, error) {
			value, err := f.defaultFunc(ctx)
			if err != nil {
				return nil, err
			}
			return defaultOf(column, f.defaultWire, value)
		}
	}

	rules := slices.Concat(own, f.rules)
	for _, late := range f.columnRules {
		rule, err := late(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("%s's rules: %w", column.Column, err))
			continue
		}
		rules = append(rules, rule)
	}
	f.presentation.apply(&base)
	if err := f.actions.apply(probe, column.Column, &base); err != nil {
		problems = append(problems, err)
	}
	base.Live = f.live.wire(f.afterStateUpdated != nil)
	unwritten := slices.Concat(hiddenOn, f.disabledOn)
	if f.disabled || f.readOnly {
		unwritten = operations
	}
	attribute := attributeOf(label)
	if f.attribute != nil {
		attribute = f.attribute.Message(context.Background())
	}
	input := bind.Input{
		Field:        column,
		Label:        label,
		Attribute:    attribute,
		Rules:        rules,
		Messages:     f.messages,
		RequiredOn:   requiredOn,
		HiddenOn:     hiddenOn,
		Unwritten:    unwritten,
		Conditions:   conditions,
		Default:      base.Default,
		DefaultFunc:  defaultFunc,
		Unique:       f.unique,
		Distinct:     f.distinct,
		UniqueWhere:  f.uniqueWhere,
		VisibleFor:   f.visibleFor,
		EditableFor:  f.editableFor,
		StateUpdated: stateUpdated(probe, f.afterStateUpdated),
	}

	return resolved{field: column, base: base, input: input}, errors.Join(problems...)
}

// hiddenOnAll returns the operations whose pages hide the field, by its
// HiddenOn and its VisibleOn, in the order of operations.
func (f *field[F]) hiddenOnAll() []schema.Operation {
	var hidden []schema.Operation
	for _, operation := range operations {
		if slices.Contains(f.hiddenOn, operation) || (len(f.visibleOn) > 0 && !slices.Contains(f.visibleOn, operation)) {
			hidden = append(hidden, operation)
		}
	}

	return hidden
}

// attributeOf returns the name that a field's validation messages give it by
// its label: the label with a lower-case first letter, as "the title field",
// but for a label that starts with an initialism, as "SEO title".
func attributeOf(label string) string {
	first, size := utf8.DecodeRuneInString(label)
	second, _ := utf8.DecodeRuneInString(label[size:])
	if first == utf8.RuneError || unicode.IsUpper(second) {
		return label
	}

	return string(unicode.ToLower(first)) + label[size:]
}

// columnOf returns the field's column.
func (f *field[F]) columnOf(probe *bind.Probe) (bind.Field, error) {
	if f.column != nil {
		return f.column(probe)
	}

	return probe.Resolve(f.ptr)
}

// defaultOf returns value, a field's default, as JSON, which must decode
// into the column's type, or into wire, the type that the field's value
// binds to, when it has one.
func defaultOf(column bind.Field, wire reflect.Type, value any) (jsontext.Value, error) {
	takes := column.Type
	if wire != nil {
		takes = wire
	}
	data, err := json.Marshal(value)
	if err == nil {
		err = json.Unmarshal(data, reflect.New(takes).Interface())
	}
	if err != nil {
		return nil, fmt.Errorf("the default of the %s field, %v, isn't a value of its column, of type %s", column.Column, value, takes)
	}

	return data, nil
}

// isNullable reports whether a field of type t writes null: a pointer, as a
// nullable column's field is.
func isNullable(t reflect.Type) bool {
	return t.Kind() == reflect.Pointer
}

// valueType returns t, or the type it points to for a nullable column.
func valueType(t reflect.Type) reflect.Type {
	if t.Kind() == reflect.Pointer {
		return t.Elem()
	}

	return t
}

// appendNew appends the operations that list doesn't hold yet.
func appendNew(list []schema.Operation, operations ...schema.Operation) []schema.Operation {
	for _, operation := range operations {
		if !slices.Contains(list, operation) {
			list = append(list, operation)
		}
	}

	return list
}
