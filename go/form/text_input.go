package form

import (
	"context"
	"encoding"
	"errors"
	"fmt"
	"maps"
	"net/netip"
	"reflect"
	"slices"
	"strings"
	"uuid"

	"go.laravel.com/db"
	"go.laravel.com/numeric"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/schema"
)

// Scalar is the type of a column that a [TextInput] edits: text, a
// [Secret], a number, a decimal, a UUID or an IP address, or a pointer to one
// for a nullable column, or the JSON column of a field that is Translatable.
type Scalar interface {
	~string | ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 |
		~float32 | ~float64 | Secret | numeric.Decimal | uuid.UUID | netip.Addr |
		*string | *int | *int8 | *int16 | *int32 | *int64 | *uint | *uint8 | *uint16 | *uint32 | *uint64 |
		*float32 | *float64 | *Secret | *numeric.Decimal | *uuid.UUID | *netip.Addr |
		db.JSON[any] | *db.JSON[any]
}

// Filament's pattern of a phone number.
const tel = `^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\./0-9]*$`

type numberRule int

const (
	decimalNumber numberRule = iota + 1
	integerNumber
)

// TextInput is a field that edits a column as a line of text, or as a
// number on a number column.
type TextInput struct {
	field[*TextInput]
	textCleaning[*TextInput]
	textRules[*TextInput]
	textKeys

	inputType       schema.TextInputType
	inputMode       schema.InputMode
	number          numberRule
	password        bool
	revealable      bool
	copyable        bool
	mergeTags       []schema.MergeTag
	mergeTagKeys    messages.Labels
	autocomplete    schema.Autocomplete
	autocapitalize  schema.Autocapitalize
	datalist        []string
	mask            *schema.Mask
	currency        string
	currencyFrom    any
	minorUnits      bool
	minValue        *float64
	maxValue        *float64
	step            *float64
	prefix          string
	suffix          string
	prefixIcon      schema.Icon
	suffixIcon      schema.Icon
	numbersOnly     []string
	currentPassword bool
}

// NewTextInput returns a field that edits the column of field, a pointer to
// a field of the probe that the resource's form function receives:
//
//	form.NewTextInput(&p.Name)
//
// Its label derives from the column's name, "Name" for name. A number
// column's input takes a number, a whole one on an integer column, and a
// decimal column's reads as one while it stays text, so that no float
// rounds its digits. An integer past what a JavaScript number holds
// exactly travels as its text both ways. A UUID column's input requires a
// UUID, and a netip.Addr column's an IP address. A page that writes a
// number column that isn't a pointer requires it, unless the field has a
// default.
func NewTextInput[V Scalar](field *V) *TextInput {
	t := &TextInput{}
	t.field = newField(t, field)
	t.localeMap = isLocaleMap(reflect.TypeFor[V]())
	t.textCleaning = textCleaning[*TextInput]{self: t}
	t.textRules = textRules[*TextInput]{self: t}
	// An empty number input sends null, which a column that isn't a pointer can't take.
	t.needsValue = isNumber(reflect.TypeFor[V]()) && !isNullable(reflect.TypeFor[V]())
	switch column := valueType(reflect.TypeFor[V]()); {
	case column == reflect.TypeFor[uuid.UUID]():
		t.UUID()
	case column == reflect.TypeFor[netip.Addr]():
		t.IP()
	case column == reflect.TypeFor[numeric.Decimal]():
		t.Numeric()
	case column.Kind() == reflect.Float32 || column.Kind() == reflect.Float64:
		t.inputType = schema.TextInputTypeNumber
		t.Numeric()
	case isNumber(column):
		t.inputType = schema.TextInputTypeNumber
		t.Integer()
	}

	return t
}

// Email requires an email address, and asks the browser for one.
func (t *TextInput) Email() *TextInput {
	t.inputType = schema.TextInputTypeEmail
	t.add("Email", rule.Email, "")

	return t
}

// Tel requires a phone number, and shows a keyboard for one.
func (t *TextInput) Tel() *TextInput {
	t.inputMode = schema.InputModeTel
	t.add("Tel", rule.Regex(tel), "")

	return t
}

// URL requires an http or https URL, and shows a keyboard for one.
func (t *TextInput) URL() *TextInput {
	t.inputMode = schema.InputModeURL
	t.add("URL", rule.URL, "")

	return t
}

// Password masks the input, and never fills it with the record's value. A
// blank password isn't written, so that leaving it empty on the edit page
// keeps the current one. Its column may be left out of the record's JSON
// with json:"-", as a password's hash is. A [Secret]'s input is masked
// without it.
func (t *TextInput) Password() *TextInput {
	t.password, t.writeOnly = true, true
	t.inputType = schema.TextInputTypePassword

	return t
}

// Revealable adds a button that shows and hides the typed password.
func (t *TextInput) Revealable() *TextInput {
	t.revealable = true

	return t
}

// Confirmed requires the same value in the field named after this one's
// column and _confirmation, as Laravel's confirmed rule does.
func (t *TextInput) Confirmed() *TextInput {
	t.checks = append(t.checks, rule.Confirmed)

	return t
}

// Copyable adds a button that copies the value to the clipboard, as for a
// token that the user pastes elsewhere.
func (t *TextInput) Copyable() *TextInput {
	t.copyable = true

	return t
}

// MergeTags adds a menu beside the input that inserts tags, as the subject of
// an email takes them, each a form.Option of its name and its label. The
// column holds a tag as the text {{ name }}, which richcontent.FillMergeTags
// fills, and the form refuses a tag that isn't one of these.
func (t *TextInput) MergeTags(tags ...SelectOption) *TextInput {
	t.mergeTags, t.mergeTagKeys = mergeTagsOf(tags)

	return t
}

type knownMergeTags struct {
	names []string
}

// Validate fails on text with a merge tag that the input doesn't offer.
func (r knownMergeTags) Validate(ctx context.Context, field validation.Field) error {
	text := reflect.Indirect(reflect.ValueOf(field.Value))
	if text.Kind() != reflect.String {
		return nil
	}
	name, unknown := richtext.UnknownMergeTag(text.String(), r.names)
	if !unknown {
		return nil
	}

	return &validation.Failure{
		Rule:    "merge_tags",
		Message: messages.Message(ctx, "validation.merge_tag"),
		Replace: map[string]string{"tag": "{{ " + name + " }}"},
	}
}

// The labels of the merge tags in the request's language.
func (t *TextInput) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	if len(t.mergeTags) == 0 {
		return nil
	}
	tags, keys := t.mergeTags, t.mergeTagKeys

	return func(ctx context.Context) (map[string]any, error) {
		return map[string]any{"mergeTags": wordedMergeTags(ctx, tags, keys)}, nil
	}
}

// Autocomplete sets what the browser may fill the input with, such as
// schema.AutocompleteUsername. A password otherwise asks for a new-password.
func (t *TextInput) Autocomplete(token schema.Autocomplete) *TextInput {
	t.autocomplete = token

	return t
}

// Autocapitalize sets how a touch keyboard capitalizes what is typed.
func (t *TextInput) Autocapitalize(autocapitalize schema.Autocapitalize) *TextInput {
	t.autocapitalize = autocapitalize

	return t
}

// Datalist offers the browser's suggestions as the user types, from
// suggestions. The user may still type another value.
func (t *TextInput) Datalist(suggestions ...string) *TextInput {
	t.datalist = append(t.datalist, suggestions...)

	return t
}

// Numeric requires a number, and shows a keyboard for one. A number column
// always does.
func (t *TextInput) Numeric() *TextInput {
	if t.number == 0 {
		t.number = decimalNumber
		t.inputMode = schema.InputModeDecimal
	}

	return t
}

// Integer requires a whole number, and shows a keyboard for one, as an
// integer column always does. A number input then steps by 1.
func (t *TextInput) Integer() *TextInput {
	t.number = integerNumber
	t.inputMode = schema.InputModeNumeric

	return t
}

// Money takes an amount of currency, an ISO 4217 code such as "VND": the
// input reads what is typed in the page's formatting locale, groups it once
// the input loses focus, shows the currency's symbol where the locale writes
// it, and submits the number.
func (t *TextInput) Money(currency string) *TextInput {
	code, err := localize.CheckCurrency(currency)
	if err != nil {
		t.problems = append(t.problems, fmt.Errorf("the input's currency: %w", err))
	}
	t.currency = code

	return t.Numeric()
}

// MoneyFrom takes an amount in the currency that field holds, a pointer to a
// field of text with an ISO 4217 code, which the input follows as the user
// changes it. The amount itself stays as it is:
//
//	form.NewCurrencySelect(&i.Currency),
//	form.NewTextInput(&i.Total).MoneyFrom(&i.Currency)
//
// While the field has no value, the amount is in the currency of Money, or a
// plain number without one. In the items of a repeater or a builder, field
// may be one of the form around them too. The panel fails to boot when the
// form has no such field.
func (t *TextInput) MoneyFrom[V ~string | *string](field *V) *TextInput {
	t.currencyFrom = field

	return t.Numeric()
}

// MinorUnits edits the amount of a column that counts the minor unit of
// Money's currency, as one stored in cents: the input shows 1999 as 19.99 in
// US dollars, as 1,999 in yen and as 1.999 in Kuwaiti dinars, and submits what
// is typed as the column counts it, rounded to a whole unit. MinValue,
// MaxValue, Step and Default count the minor unit too, and a message says a
// bound as the amount: MinValue(1000) asks for at least 10.00 USD. The arrows
// step by one of the currency, unless Step sets another interval. The panel
// fails to boot when the input has no currency. Where MoneyFrom takes it from
// a field, name the one to start with too, and keep a bound of zero alone,
// since any other is another amount in each currency.
func (t *TextInput) MinorUnits() *TextInput {
	t.minorUnits = true

	return t
}

// Mask writes what is typed through mask: a sum of money with fixed
// separators on a number column, which keeps its number, or a fixed shape of
// text, in which 9 stands for a digit, a for a letter and * for either,
// which the server requires too.
func (t *TextInput) Mask(mask schema.Mask) *TextInput {
	if mask.Pattern != nil {
		browser, server := patternRegex(*mask.Pattern)
		t.patterns = append(t.patterns, browser)
		t.checks = append(t.checks, rule.Regex(server))
	}
	t.mask = &mask

	return t
}

// MinValue requires a number of at least min.
func (t *TextInput) MinValue(min float64) *TextInput {
	t.minValue = &min

	return t
}

// MaxValue requires a number of at most max.
func (t *TextInput) MaxValue(max float64) *TextInput {
	t.maxValue = &max

	return t
}

// Step sets the interval that the input's arrows step by, such as 0.01 for
// money. Only the browser checks it.
func (t *TextInput) Step(step float64) *TextInput {
	t.step = &step

	return t
}

// PrefixAction adds an action at the start of the input's box.
func (t *TextInput) PrefixAction(action Action) *TextInput {
	t.actions.prefix = append(t.actions.prefix, action)

	return t
}

// SuffixAction adds an action at the end of the input's box, such as one
// that copies its value.
func (t *TextInput) SuffixAction(action Action) *TextInput {
	t.actions.suffix = append(t.actions.suffix, action)

	return t
}

// Prefix shows text before the input, such as https:// or a currency sign.
// It isn't part of the value.
func (t *TextInput) Prefix[T i18n.Words](prefix T) *TextInput {
	var key *i18n.Label
	t.prefix, key = messages.WordsOf(prefix)
	t.set("prefix", key)

	return t
}

// Suffix shows text after the input, such as a unit. It isn't part of the
// value.
func (t *TextInput) Suffix[T i18n.Words](suffix T) *TextInput {
	var key *i18n.Label
	t.suffix, key = messages.WordsOf(suffix)
	t.set("suffix", key)

	return t
}

// PrefixIcon shows an icon before the input, after the prefix.
func (t *TextInput) PrefixIcon(icon schema.Icon) *TextInput {
	t.prefixIcon = icon

	return t
}

// SuffixIcon shows an icon after the input, before the suffix.
func (t *TextInput) SuffixIcon(icon schema.Icon) *TextInput {
	t.suffixIcon = icon

	return t
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (t *TextInput) Default(value any) *TextInput {
	t.setDefault(value)

	return t
}

func (t *TextInput) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	var own []validation.Rule
	switch t.number {
	case decimalNumber:
		own = append(own, rule.Numeric)
	case integerNumber:
		own = append(own, rule.Integer)
	}
	own = append(own, t.lengthRules()...)
	if t.minValue != nil {
		own = append(own, rule.Min(*t.minValue))
	}
	if t.maxValue != nil {
		own = append(own, rule.Max(*t.maxValue))
	}
	own = append(own, t.checks...)
	if len(t.mergeTags) > 0 {
		names := make([]string, len(t.mergeTags))
		for i, tag := range t.mergeTags {
			names[i] = tag.Name
		}
		own = append(own, knownMergeTags{names})
	}
	resolved, err := t.resolve(probe, own...)
	currencyFrom := ""
	if t.currencyFrom != nil {
		column, problem := probe.ResolveRead(t.currencyFrom)
		if problem != nil {
			err = errors.Join(err, fmt.Errorf("the currency of the %s field: %w", resolved.field.Column, problem))
		}
		currencyFrom, resolved.input.CurrencyFrom = column.Column, column.Column
	}
	switch {
	case t.minorUnits && currencyFrom != "":
		if amount, ok := codes.Amount("1999", t.currency); ok {
			resolved.input.Describes = "An amount in the smallest unit of the currency in `" + strings.ReplaceAll(currencyFrom, bind.Outer, "") + "`: 1999 is " + amount + "."
		}
	case t.minorUnits:
		for i, inner := range resolved.input.Rules {
			if check, ok := inner.(rule.Check); ok {
				resolved.input.Rules[i] = amountRule{Check: check, currency: t.currency}
			}
		}
		if amount, ok := codes.Amount("1999", t.currency); ok {
			resolved.input.Describes = "An amount in the smallest unit of " + t.currency + ": 1999 is " + amount + "."
		}
	}
	if err := errors.Join(append(slices.Clone(t.invalid), err)...); err != nil {
		return schema.Component{}, nil, err
	}
	if err := t.check(resolved.field); err != nil {
		return schema.Component{}, nil, err
	}
	password, inputType := t.password, t.inputType
	if isSecret(resolved.field.Type) {
		password, inputType = true, schema.TextInputTypePassword
	}
	input := &schema.TextInput{
		FieldBase:      resolved.base,
		Type:           inputType,
		InputMode:      t.inputMode,
		Autocomplete:   t.autocomplete,
		Autocapitalize: t.autocapitalize,
		Datalist:       t.datalist,
		Mask:           t.mask,
		MergeTags:      t.mergeTags,
		MinValue:       t.minValue,
		MaxValue:       t.maxValue,
		Step:           t.step,
		PrefixIcon:     t.prefixIcon,
		SuffixIcon:     t.suffixIcon,
	}
	if t.revealable {
		input.Revealable = new(true)
	}
	if t.copyable {
		input.Copyable = new(true)
	}
	if t.minorUnits {
		input.MinorUnits = new(true)
	}
	for value, text := range map[**string]string{&input.Prefix: t.prefix, &input.Suffix: t.suffix, &input.Currency: t.currency, &input.CurrencyFrom: currencyFrom} {
		if text != "" {
			*value = new(text)
		}
	}
	input.MinLength, input.MaxLength = t.lengths()
	input.Pattern = t.pattern()
	if isNullable(resolved.field.Type) {
		input.Nullable = new(true)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{TextInput: input})
	if valueType(resolved.field.Type) == reflect.TypeFor[uuid.UUID]() {
		// A UUID binds as text, so that rule.UUID's message names a value
		// that doesn't parse.
		resolved.input.Wire = reflect.TypeFor[string]()
		if isNullable(resolved.field.Type) {
			resolved.input.Wire = reflect.TypeFor[*string]()
		}
		resolved.input.Dehydrate = dehydrateText
	}
	resolved.input.Clean = t.cleaner(isNullable(resolved.field.Type), password)
	resolved.input.Password = password
	resolved.input.AnyLength = t.maxLength == nil && !password
	resolved.input.CurrentPassword = t.currentPassword

	return component, []bind.Input{resolved.input}, err
}

func (t *TextInput) check(column bind.Field) error {
	numeric := isNumber(column.Type)
	switch {
	case !numeric && (t.minValue != nil || t.maxValue != nil || t.step != nil):
		return fmt.Errorf("the %s field is text, which MinValue, MaxValue and Step can't bound: use MinLength and MaxLength", column.Column)
	case numeric && t.password:
		return fmt.Errorf("the %s field is a number, which Password can't mask: use it on a text column", column.Column)
	case numeric && len(t.mergeTags) > 0:
		return fmt.Errorf("the %s field is a number, which MergeTags can't fill: use a text column", column.Column)
	case t.inputType == schema.TextInputTypeEmail && len(t.mergeTags) > 0:
		return fmt.Errorf("the %s field takes an email address, which no merge tag is: drop Email or MergeTags", column.Column)
	case numeric && len(t.textOnly) > 0:
		return fmt.Errorf("the %s field is a number, which %s can't check: use a text column", column.Column, strings.Join(t.textOnly, " and "))
	case t.minorUnits && t.currency == "":
		return fmt.Errorf("the %s field has MinorUnits without a currency, whose digits the amount needs: call Money too", column.Column)
	case t.minorUnits && t.currencyFrom != nil && t.hasBoundOfACurrency():
		return fmt.Errorf("the %s field bounds an amount in minor units whose currency another field holds, and 1000 is 10.00 in US dollars and 1,000 in yen: keep a bound of zero alone, and check any other in a rule", column.Column)
	case t.revealable && !t.password && !isSecret(column.Type):
		return fmt.Errorf("the %s field reveals a password that it doesn't mask: call Password before Revealable", column.Column)
	case t.currentPassword && !t.password && !isSecret(column.Type):
		return fmt.Errorf("the %s field takes the current password without masking it: call Password", column.Column)
	case !isNumber(column.Type) && len(t.numbersOnly) > 0:
		return fmt.Errorf("the %s field is text, which %s compares as a number: use it on a number's column", column.Column, strings.Join(t.numbersOnly, " and "))
	}

	return unnamedMergeTag(column.Column, t.mergeTags)
}

// A bound other than zero is another amount in each currency.
func (t *TextInput) hasBoundOfACurrency() bool {
	return optional.Value(t.minValue) != 0 || optional.Value(t.maxValue) != 0 || len(t.numbersOnly) > 0
}

// A field that isn't in the form has no value to follow.
func currencyProblems(inputs []bind.Input, what string) []error {
	var problems []error
	for _, input := range inputs {
		from := input.CurrencyFrom
		if from == "" || strings.HasPrefix(from, bind.Outer) || slices.ContainsFunc(inputs, func(other bind.Input) bool { return other.Field.Column == from }) {
			continue
		}
		problems = append(problems, fmt.Errorf("the %s field takes the currency of its amount from %s, which no field of %s writes: add a field of that column, or read one of the form around an item", input.Field.Column, from, what))
	}

	return problems
}

// amountRule says the bound of an amount in minor units as the amount that
// the input shows.
type amountRule struct {
	rule.Check

	currency string
}

func (r amountRule) Validate(ctx context.Context, field validation.Field) error {
	err := r.Check.Validate(ctx, field)
	failure, ok := errors.AsType[*validation.Failure](err)
	if !ok || !slices.Contains([]string{"min", "max", "multiple_of", "gt", "gte", "lt", "lte"}, failure.Rule) {
		return err
	}
	worded := *failure
	worded.Replace = maps.Clone(failure.Replace)
	for name, bound := range failure.Replace {
		if amount, ok := codes.Amount(bound, r.currency); ok {
			worded.Replace[name] = amount
		}
	}

	return &worded
}

func (r amountRule) ResolveField(resolve func(ptr any) string) validation.Rule {
	if check, ok := r.Check.ResolveField(resolve).(rule.Check); ok {
		r.Check = check
	}

	return r
}

func dehydrateText(wire, column reflect.Value) error {
	if wire.Kind() == reflect.Pointer {
		if wire.IsNil() {
			column.SetZero()
			return nil
		}
		wire = wire.Elem()
	}
	if column.Kind() == reflect.Pointer {
		column.Set(reflect.New(column.Type().Elem()))
		column = column.Elem()
	}
	if wire.String() == "" {
		column.SetZero()
		return nil
	}

	return column.Addr().Interface().(encoding.TextUnmarshaler).UnmarshalText([]byte(wire.String()))
}

// A JavaScript pattern with the v flag reads \u{hex}, and Go's regexp \x{hex}.
func patternRegex(pattern string) (browser, server string) {
	var b, g strings.Builder
	for _, r := range pattern {
		switch r {
		case '9':
			b.WriteString("[0-9]")
			g.WriteString("[0-9]")
		case 'a':
			b.WriteString("[A-Za-z]")
			g.WriteString("[A-Za-z]")
		case '*':
			b.WriteString("[A-Za-z0-9]")
			g.WriteString("[A-Za-z0-9]")
		default:
			fmt.Fprintf(&b, "\\u{%x}", r)
			fmt.Fprintf(&g, "\\x{%x}", r)
		}
	}

	return "^" + b.String() + "$", "^" + g.String() + "$"
}
