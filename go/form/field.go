package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/str"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

var operations = []schema.Operation{schema.OperationCreate, schema.OperationEdit, schema.OperationView}

type field[Self any] struct {
	self Self
	site callsite.Site
	ptr  any
	// column, when set, resolves the field's column in place of ptr, as a relationship's field does.
	column func(probe *bind.Probe) (bind.Field, error)
	// writeOnly takes a column that the record's JSON leaves out, which the field never shows.
	writeOnly bool

	label    string
	labelKey *i18n.Label
	// The label that the column's name gives a field that sets none, which
	// the panel's attribute map may word, as the field binds it.
	attributeLabel      *i18n.Label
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
	helperTextHTMLKey   *i18n.Label
	hint                string
	hintHTML            string
	hintKey             *i18n.Label
	hintHTMLKey         *i18n.Label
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
	// The type that the value binds to in place of its column's, such as the list of tags that a text column stores joined.
	defaultWire       reflect.Type
	unique            bool
	distinct          bool
	uniqueWhere       func(query rows.Rows) rows.Rows
	uniqueIn          reflect.Type
	rules             []validation.Rule
	columnRules       []func(probe *bind.Probe) (validation.Rule, error)
	attribute         *i18n.Label
	messages          map[string]i18n.Label
	visibleFor        *bind.Ability
	editableFor       *bind.Ability
	presentation      presentation
	actions           fieldActions
	live              live
	afterStateUpdated func(ctx context.Context, state *State) error
	hooks             stateHooks
	problems          []error
	// The column takes no empty value, as a number that isn't a pointer, so a write without a default requires it.
	needsValue bool
	// Nor can the column hold that nothing is chosen, so the page marks the field, while a create that leaves it out
	// keeps the column's default.
	needsChoice bool

	translatable    bool
	requiredLocales []string
	// A text field over a JSON column keeps a value for each content locale, which only Translatable writes.
	localeMap bool
}

func newField[Self any](self Self, ptr any) field[Self] {
	return field[Self]{self: self, site: callsite.Here(), ptr: ptr}
}

func (f *field[Self]) declaredAt() callsite.Site { return f.site }

// Label sets the field's label in place of the one its column's name gives,
// "Created at" for created_at:
//
//	form.NewTextInput(&p.Title).Label("Headline")
func (f *field[Self]) Label[T i18n.Words](label T) Self {
	f.label, f.labelKey = messages.WordsOf(label)

	return f.self
}

// Required requires a value on every page the field is on.
func (f *field[Self]) Required() Self {
	f.required = true

	return f.self
}

// RequiredOn requires a value on the pages of operations alone, such as an
// address that only a new customer has to give:
//
//	form.NewTextInput(&c.Email).Email().RequiredOn(schema.OperationCreate)
func (f *field[Self]) RequiredOn(operations ...schema.Operation) Self {
	f.requiredOn = appendNew(f.requiredOn, operations...)

	return f.self
}

// Translatable keeps a value for each of the panel's content locales, of
// which a switcher at the top of the form shows one or two, in a JSON column
// that maps each locale to its value, such as {"en": "Hello", "vi": "Xin
// chào"}, a db.JSON[any] field of the model:
//
//	form.NewTextInput(&m.Title).Translatable().Required()
//
// Each locale is validated on every save, with its errors under title.vi, a
// blank value removes its locale, and a locale that the panel doesn't list
// keeps its value. An expression reads the panel's first locale's value. The
// panel's TranslationDriver reads and writes the column, and the panel fails
// to boot without one, when the driver doesn't translate the column, and when
// the field's column isn't a db.JSON[any].
func (f *field[Self]) Translatable() Self {
	f.translatable = true

	return f.self
}

// RequiredLocales requires a value in each of locales on every page the
// field is on, where Required requires one in the panel's first content
// locale alone. The panel fails to boot when one isn't a content locale of
// the panel.
func (f *field[Self]) RequiredLocales(locales ...string) Self {
	f.requiredLocales = make([]string, len(locales))
	for i, locale := range locales {
		f.requiredLocales[i] = strings.ReplaceAll(locale, "_", "-")
	}
	f.required = true

	return f.self
}

// RequiredWhen requires a value while expression holds over the form's
// values, in the browser and on the server. It replaces the expressions that
// RequiredIf and the like gave the field before it.
func (f *field[Self]) RequiredWhen(expression *Expression) Self {
	f.requiredWhen = expression

	return f.self
}

func (f *field[Self]) addRequiredWhen(expression *Expression) Self {
	if f.requiredWhen == nil {
		f.requiredWhen = expression
	} else {
		f.requiredWhen = f.requiredWhen.Or(expression)
	}

	return f.self
}

// Disabled shows the field without letting the user change it, and the
// panel never writes it, whatever value a request carries for it.
func (f *field[Self]) Disabled() Self {
	f.disabled = true

	return f.self
}

// DisabledOn disables the field on the pages of operations alone.
func (f *field[Self]) DisabledOn(operations ...schema.Operation) Self {
	f.disabledOn = appendNew(f.disabledOn, operations...)

	return f.self
}

// DisabledWhen disables the field while expression holds over the form's
// values. A disabled field submits nothing.
func (f *field[Self]) DisabledWhen(expression *Expression) Self {
	f.disabledWhen = expression

	return f.self
}

// HiddenOn hides the field on the pages of operations, where the panel never
// writes it.
func (f *field[Self]) HiddenOn(operations ...schema.Operation) Self {
	f.hiddenOn = appendNew(f.hiddenOn, operations...)

	return f.self
}

// VisibleOn shows the field on the pages of operations alone, and hides it
// on the others, as HiddenOn does. Each call adds to the earlier ones.
func (f *field[Self]) VisibleOn(operations ...schema.Operation) Self {
	f.visibleOn = appendNew(f.visibleOn, operations...)

	return f.self
}

// HiddenWhen hides the field while expression holds over the form's values.
// A hidden field submits nothing, unless it is DehydratedWhenHidden.
func (f *field[Self]) HiddenWhen(expression *Expression) Self {
	f.hiddenWhen = expression

	return f.self
}

// VisibleWhen shows the field only while expression holds over the form's
// values, such as a publish date while the post is published:
//
//	form.NewDateTimePicker(&p.PublishedAt).VisibleWhen(form.Field(&p.Published).IsTrue())
func (f *field[Self]) VisibleWhen(expression *Expression) Self {
	f.visibleWhen = expression

	return f.self
}

// DehydratedWhenHidden keeps the field's value while a condition hides it:
// the form submits it, and the panel validates and writes it, as it does a
// shown field's.
func (f *field[Self]) DehydratedWhenHidden() Self {
	f.dehydratedWhenHide = true

	return f.self
}

// ReadOnly shows the field's value without letting the user change it. Like
// a disabled field, it submits nothing, and the panel never writes it.
func (f *field[Self]) ReadOnly() Self {
	f.readOnly = true

	return f.self
}

// VisibleFor shows the field only to the users whom ability allows, a
// policy's function without a record, which the panel asks when it builds a
// page and again when it validates. For any other user the pages leave the
// field and its value out, and the panel neither validates nor writes it:
//
//	form.NewTextInput(&p.Fee).VisibleFor(policies.ViewFee)
func (f *field[Self]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	f.visibleFor = bind.AbilityOf(ability)

	return f.self
}

// EditableFor lets only the users whom ability allows change the field, as
// VisibleFor lets them see it. Any other user sees it read-only, and the
// panel neither validates nor writes it.
func (f *field[Self]) EditableFor[U any, A ~func() auth.Ability[U]](ability A) Self {
	f.editableFor = bind.AbilityOf(ability)

	return f.self
}

// Placeholder sets the text that the empty field shows.
func (f *field[Self]) Placeholder[T i18n.Words](placeholder T) Self {
	f.placeholder, f.placeholderKey = messages.WordsOf(placeholder)

	return f.self
}

// HelperText sets the text below the field that says what it holds, as
// words or as form.Markdown:
//
//	form.NewTextInput(&p.Title).HelperText(form.Markdown("Read [the style guide](https://theforge.test/style)."))
func (f *field[Self]) HelperText[T interface{ TextOrMarkdown | i18n.Label }](text T) Self {
	f.helperText, f.helperTextHTML, f.helperTextKey, f.helperTextHTMLKey = labelledTextOf(text)

	return f.self
}

// Hint sets a short note beside the label, as words or as
// form.Markdown.
func (f *field[Self]) Hint[T interface{ TextOrMarkdown | i18n.Label }](hint T) Self {
	f.hint, f.hintHTML, f.hintKey, f.hintHTMLKey = labelledTextOf(hint)

	return f.self
}

// HintIcon sets the icon beside the hint, such as "info".
func (f *field[Self]) HintIcon(icon schema.Icon) Self {
	f.hintIcon = icon

	return f.self
}

// HintIconTooltip sets the tooltip of the hint's icon, which then shows as a
// button that the keyboard reaches.
func (f *field[Self]) HintIconTooltip[T i18n.Words](tooltip T) Self {
	f.hintIconTooltip, f.hintIconTooltipKey = messages.WordsOf(tooltip)

	return f.self
}

// HintColor sets the color of the hint and its icon.
func (f *field[Self]) HintColor(color schema.Color) Self {
	f.hintColor = color

	return f.self
}

// HiddenLabel reads the label out to screen readers alone.
func (f *field[Self]) HiddenLabel() Self {
	f.hiddenLabel = true

	return f.self
}

// InlineLabel puts the label beside the input rather than above it, from the
// sm container size up.
func (f *field[Self]) InlineLabel() Self {
	f.inlineLabel = true

	return f.self
}

// WithoutRequiredMark leaves out the mark that a required field's label
// shows.
func (f *field[Self]) WithoutRequiredMark() Self {
	f.withoutRequiredMark = true

	return f.self
}

// Autofocus focuses the field when the page opens.
func (f *field[Self]) Autofocus() Self {
	f.autofocus = true

	return f.self
}

// ColumnSpan spans columns of the form's grid, from 1 to 255.
func (f *field[Self]) ColumnSpan(columns int) Self {
	f.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))}

	return f.self
}

// ColumnSpanFull spans every column of the form's grid.
func (f *field[Self]) ColumnSpanFull() Self {
	f.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}

	return f.self
}

// ResponsiveColumnSpan spans columns of the form's grid by the container's
// size, as ColumnSpan does at every size:
//
//	field.ResponsiveColumnSpan(schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSizeLG, schema.NewColumnSpan(2)))
func (f *field[Self]) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) Self {
	f.columnSpan = &span

	return f.self
}

// ColumnStart starts the field at a column of the form's grid, which may
// follow the container's size:
//
//	field.ColumnStart(schema.NewResponsive(1).From(schema.ContainerSizeXL, 2))
func (f *field[Self]) ColumnStart(start schema.Responsive[int]) Self {
	f.columnStart = new(grid.Counts(start))

	return f.self
}

// ColumnOrder sets where the field sits in the grid's order: before the
// others below zero, after them above it.
func (f *field[Self]) ColumnOrder(order schema.Responsive[int]) Self {
	f.columnOrder = &order

	return f.self
}

// DeriveFrom fills the field from the value of other, a pointer to another
// field of the probe, as the user types it, until the user edits this one,
// as derive turns it, such as a slug from a title:
//
//	form.NewTextInput(&p.Slug).DeriveFrom(&p.Title, schema.DeriveTransformSlug)
func (f *field[Self]) DeriveFrom[V any](other *V, derive schema.DeriveTransform) Self {
	f.deriveFrom = &derivation{fields: []any{other}, transform: derive}

	return f.self
}

// DeriveFromTemplate fills the field from template, whose {} take the values
// of fields in order, as the user types them, until the user edits this one.
// {{ and }} write a brace:
//
//	form.NewTextInput(&p.Keywords).DeriveFromTemplate("{} | {}", &p.Title, &p.Category)
func (f *field[Self]) DeriveFromTemplate(template string, fields ...any) Self {
	f.deriveFrom = &derivation{fields: fields, template: template, isTemplate: true}

	return f.self
}

// Unique requires a value that no other record of the resource's model
// holds, leaving out the record that the edit page updates. A page's form
// has no model, and takes UniqueIn.
func (f *field[Self]) Unique() Self {
	f.unique = true

	return f.self
}

// Distinct requires a value that no other item of the repeater or builder
// holding the field has, such as a speaker's GitHub handle. The error marks
// the later of two items alike. A toggle or checkbox may be on in one item at
// most, and each option of a multiple choice may be chosen in one item at
// most. Blank values don't count.
func (f *field[Self]) Distinct() Self {
	f.distinct = true

	return f.self
}

// Rules adds Laravel Go's validation rules, which run on the value that
// the request sends for the field after the field's own:
//
//	form.NewTextInput(&p.SKU).Rules(rule.AlphaDash)
func (f *field[Self]) Rules(rules ...validation.Rule) Self {
	f.rules = append(f.rules, rules...)

	return f.self
}

func (f *field[Self]) setDefault(value any) {
	f.defaultValue, f.hasDefault = value, true
}

func (f *field[Self]) defaultUnlessSet(value any) {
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
func (f *field[Self]) DefaultFunc[V any](fill func(ctx context.Context) (V, error)) Self {
	f.defaultFunc = func(ctx context.Context) (any, error) { return fill(ctx) }
	f.defaultType = reflect.TypeFor[V]()

	return f.self
}

type resolved struct {
	field bind.Field
	base  schema.FieldBase
	input bind.Input
}

// The rules of the field's own type come before the shared ones.
func (f *field[Self]) resolve(probe *bind.Probe, own ...validation.Rule) (resolved, error) {
	column, err := f.columnOf(probe)
	if err != nil {
		return resolved{}, err
	}
	problems := append(slices.Clone(f.problems),
		f.visibleFor.Problem("the "+column.Column+" field's VisibleFor"), f.editableFor.Problem("the "+column.Column+" field's EditableFor"))
	label := f.label
	f.attributeLabel = nil
	if label == "" {
		label = column.Label()
		f.attributeLabel = new(i18n.AttributeLabel(column.Column))
	}
	// No record holds an extra input for the View page to show.
	if column.Extra {
		f.hiddenOn = appendNew(f.hiddenOn, schema.OperationView)
	}
	hiddenOn := f.hiddenOnAll()
	requiredOn := slices.Clone(f.requiredOn)
	if f.required {
		requiredOn = operations
	}
	markedOn := slices.Clone(requiredOn)
	if (f.needsValue || f.needsChoice) && !f.hasDefault && f.defaultFunc == nil {
		for _, operation := range operations {
			if !slices.Contains(hiddenOn, operation) && !slices.Contains(f.disabledOn, operation) && !f.disabled && !f.readOnly {
				markedOn = appendNew(markedOn, operation)
			}
		}
		if f.needsValue {
			requiredOn = markedOn
		}
	}
	required := !slices.ContainsFunc(operations, func(operation schema.Operation) bool {
		return !slices.Contains(markedOn, operation)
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
		base.RequiredOn = markedOn
	}
	if f.translatable {
		base.Translatable = new(true)
		base.RequiredLocales = f.requiredLocales
	}
	problems = append(problems, f.translationProblems(column)...)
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
	var readOnlyOn []schema.Operation
	if f.readOnly && !f.disabled {
		readOnlyOn = slices.DeleteFunc(slices.Clone(operations), func(operation schema.Operation) bool {
			return slices.Contains(f.disabledOn, operation)
		})
	}
	attribute := attributeOf(label)
	if f.attribute != nil {
		attribute = f.attribute.Message(context.Background())
	}
	input := bind.Input{
		Site:         f.site,
		Field:        column,
		Label:        label,
		Attribute:    attribute,
		Rules:        rules,
		Messages:     f.messages,
		RequiredOn:   requiredOn,
		NeedsValue:   f.needsValue || f.needsChoice,
		HiddenOn:     hiddenOn,
		Unwritten:    unwritten,
		ReadOnlyOn:   readOnlyOn,
		Conditions:   conditions,
		Default:      base.Default,
		DefaultFunc:  defaultFunc,
		Unique:       f.unique,
		Distinct:     f.distinct,
		UniqueWhere:  f.uniqueWhere,
		UniqueIn:     f.uniqueIn,
		VisibleFor:   f.visibleFor,
		EditableFor:  f.editableFor,
		StateUpdated: stateUpdated(probe, f.afterStateUpdated),
		// A Secret is a password whichever field holds it.
		Password: isSecret(column.Type),

		Translatable:    f.translatable,
		RequiredLocales: f.requiredLocales,
	}
	if f.translatable {
		// A request binds a db.JSON as an object of its own fields, so the map of locales binds as the JSON that it
		// holds, which the translations' own validation checks.
		input.Wire, input.Dehydrate = unwrapped(column.Type)
	}

	return resolved{field: column, base: base, input: input}, errors.Join(problems...)
}

func (f *field[Self]) translationProblems(column bind.Field) []error {
	var problems []error
	switch {
	case f.translatable && !isLocaleMap(column.Type):
		problems = append(problems, fmt.Errorf("the %s field is Translatable, which keeps a value for each content locale in a JSON column: make its field a db.JSON[any], or drop Translatable", column.Column))
	case f.localeMap && !f.translatable:
		problems = append(problems, fmt.Errorf("the %s field writes text to a JSON column, which keeps a value for each content locale: add Translatable", column.Column))
	case f.translatable && f.unique:
		problems = append(problems, fmt.Errorf("the %s field is Translatable, and Unique can't compare a value across its locales: drop it, and check the locale that must be unique with a rule over its JSON path", column.Column))
	}

	return problems
}

func isLocaleMap(t reflect.Type) bool {
	return valueType(t) == reflect.TypeFor[db.JSON[any]]()
}

func (f *field[Self]) hiddenOnAll() []schema.Operation {
	var hidden []schema.Operation
	for _, operation := range operations {
		if slices.Contains(f.hiddenOn, operation) || (len(f.visibleOn) > 0 && !slices.Contains(f.visibleOn, operation)) {
			hidden = append(hidden, operation)
		}
	}

	return appendUnknown(hidden, f.hiddenOn, f.visibleOn)
}

// The panel's boot names an operation that isn't one, so the schema keeps it.
func appendUnknown(list []schema.Operation, declared ...[]schema.Operation) []schema.Operation {
	for _, operation := range slices.Concat(declared...) {
		if !slices.Contains(operations, operation) {
			list = appendNew(list, operation)
		}
	}

	return list
}

// A label that starts with an initialism keeps its case, as "SEO title".
func attributeOf(label string) string {
	_, size := utf8.DecodeRuneInString(label)
	if second, _ := utf8.DecodeRuneInString(label[size:]); unicode.IsUpper(second) {
		return label
	}

	return str.LowerFirst(label)
}

func (f *field[Self]) columnOf(probe *bind.Probe) (bind.Field, error) {
	if f.column != nil {
		return f.column(probe)
	}

	if f.writeOnly {
		return probe.ResolveWriteOnly(f.ptr)
	}

	return probe.Resolve(f.ptr)
}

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

// A column that isn't a pointer can't hold that nothing is chosen, unless an empty option says so, and a list holds
// that as none.
func needsChoice(column reflect.Type, options ...string) bool {
	if inner, ok := bind.JSONValue(column); ok {
		column = inner
	}

	return !isNullable(column) && !bind.IsList(column) && !slices.Contains(options, "")
}

func isNullable(t reflect.Type) bool {
	return t.Kind() == reflect.Pointer
}

func valueType(t reflect.Type) reflect.Type {
	if t.Kind() == reflect.Pointer {
		return t.Elem()
	}

	return t
}

func appendNew(list []schema.Operation, operations ...schema.Operation) []schema.Operation {
	for _, operation := range operations {
		if !slices.Contains(list, operation) {
			list = append(list, operation)
		}
	}

	return list
}
