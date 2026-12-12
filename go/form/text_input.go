package form

import (
	"encoding"
	"fmt"
	"net/netip"
	"reflect"
	"regexp"
	"strings"
	"uuid"

	"go.laravel.com/numeric"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Scalar is the type of a column that a [TextInput] edits: text, a number,
// a decimal, a UUID or an IP address, or a pointer to one for a nullable
// column.
type Scalar interface {
	~string | ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 |
		~float32 | ~float64 | numeric.Decimal | uuid.UUID | netip.Addr |
		*string | *int | *int8 | *int16 | *int32 | *int64 | *uint | *uint8 | *uint16 | *uint32 | *uint64 |
		*float32 | *float64 | *numeric.Decimal | *uuid.UUID | *netip.Addr
}

// uuidPattern is the browser's pattern of a hyphenated UUID, which rule.UUID
// requires on the server.
const uuidPattern = `^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$`

// tel is Filament's pattern of a phone number.
const tel = `^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\./0-9]*$`

// numberRule is the rule that checks that the input is a number.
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

	inputType       schema.TextInputType
	inputMode       schema.InputMode
	number          numberRule
	address         bool
	password        bool
	revealable      bool
	copyable        bool
	autocomplete    schema.Autocomplete
	autocapitalize  schema.Autocapitalize
	datalist        []string
	mask            *schema.Mask
	currency        string
	minValue        *float64
	maxValue        *float64
	step            *float64
	prefix          string
	suffix          string
	prefixIcon      schema.Icon
	suffixIcon      schema.Icon
	maxLength       int
	minLength       int
	patterns        []string
	textRules       []validation.Rule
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
	t.textCleaning = textCleaning[*TextInput]{self: t}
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
	t.textRules = append(t.textRules, rule.Email)

	return t
}

// Tel requires a phone number, and shows a keyboard for one.
func (t *TextInput) Tel() *TextInput {
	t.inputMode = schema.InputModeTel
	t.textRules = append(t.textRules, rule.Regex(tel))

	return t
}

// URL requires an http or https URL, and shows a keyboard for one.
func (t *TextInput) URL() *TextInput {
	t.inputMode = schema.InputModeURL
	t.textRules = append(t.textRules, rule.URL)

	return t
}

// IP requires an IPv4 or IPv6 address, without a zone.
func (t *TextInput) IP() *TextInput {
	t.address = true
	t.textRules = append(t.textRules, rule.IP)

	return t
}

// IPv4 requires an IPv4 address.
func (t *TextInput) IPv4() *TextInput {
	t.address = true
	t.textRules = append(t.textRules, rule.IPv4)

	return t
}

// IPv6 requires an IPv6 address, without a zone.
func (t *TextInput) IPv6() *TextInput {
	t.address = true
	t.textRules = append(t.textRules, rule.IPv6)

	return t
}

// UUID requires a hyphenated UUID, such as
// 7c9e6679-7425-40de-944b-e07fc1f90ae7. The browser checks it too.
func (t *TextInput) UUID() *TextInput {
	t.address = true
	t.patterns = append(t.patterns, uuidPattern)
	t.textRules = append(t.textRules, rule.UUID)

	return t
}

// Password masks the input, and never fills it with the record's value. A
// blank password isn't written, so that leaving it empty on the edit page
// keeps the current one.
func (t *TextInput) Password() *TextInput {
	t.password = true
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
	t.textRules = append(t.textRules, rule.Confirmed)

	return t
}

// Copyable adds a button that copies the value to the clipboard, as for a
// token that the user pastes elsewhere.
func (t *TextInput) Copyable() *TextInput {
	t.copyable = true

	return t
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
	if len(currency) != 3 || strings.IndexFunc(currency, func(r rune) bool { return (r < 'a' || r > 'z') && (r < 'A' || r > 'Z') }) >= 0 {
		t.problems = append(t.problems, fmt.Errorf("the currency %q isn't an ISO 4217 code, such as \"EUR\"", currency))
	}
	t.currency = strings.ToUpper(currency)

	return t.Numeric()
}

// Mask writes what is typed through mask: a sum of money with fixed
// separators on a number column, which keeps its number, or a fixed shape of
// text, in which 9 stands for a digit, a for a letter and * for either,
// which the server requires too.
func (t *TextInput) Mask(mask schema.Mask) *TextInput {
	if mask.Pattern != nil {
		browser, server := patternRegex(*mask.Pattern)
		t.patterns = append(t.patterns, browser)
		t.textRules = append(t.textRules, rule.Regex(server))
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
func (t *TextInput) Prefix(prefix string) *TextInput {
	t.prefix = prefix

	return t
}

// Suffix shows text after the input, such as a unit. It isn't part of the
// value.
func (t *TextInput) Suffix(suffix string) *TextInput {
	t.suffix = suffix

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

// MaxLength limits the value to length characters, in the browser and in the
// panel's validation.
func (t *TextInput) MaxLength(length int) *TextInput {
	t.maxLength = length

	return t
}

// MinLength requires at least length characters, in the browser and in the
// panel's validation.
func (t *TextInput) MinLength(length int) *TextInput {
	t.minLength = length

	return t
}

// Regex requires a value that pattern matches, in the browser and in the
// panel's validation, such as a slug's ^[a-z0-9]+(?:-[a-z0-9]+)*$.
func (t *TextInput) Regex(pattern string) *TextInput {
	if _, err := regexp.Compile(pattern); err != nil {
		t.problems = append(t.problems, fmt.Errorf("the pattern %q doesn't compile: %w", pattern, err))
		return t
	}
	t.patterns = append(t.patterns, pattern)
	t.textRules = append(t.textRules, rule.Regex(pattern))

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
	if t.minLength > 0 {
		own = append(own, rule.Min(t.minLength))
	}
	if t.maxLength > 0 {
		own = append(own, rule.Max(t.maxLength))
	}
	if t.minValue != nil {
		own = append(own, rule.Min(*t.minValue))
	}
	if t.maxValue != nil {
		own = append(own, rule.Max(*t.maxValue))
	}
	own = append(own, t.textRules...)
	resolved, err := t.resolve(probe, own...)
	if err != nil {
		return schema.Component{}, nil, err
	}
	if err := t.check(resolved.field); err != nil {
		return schema.Component{}, nil, err
	}
	input := &schema.TextInput{
		FieldBase:      resolved.base,
		Type:           t.inputType,
		InputMode:      t.inputMode,
		Autocomplete:   t.autocomplete,
		Autocapitalize: t.autocapitalize,
		Datalist:       t.datalist,
		Mask:           t.mask,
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
	for value, text := range map[**string]string{&input.Prefix: t.prefix, &input.Suffix: t.suffix, &input.Currency: t.currency} {
		if text != "" {
			*value = new(text)
		}
	}
	if t.maxLength > 0 {
		input.MaxLength = new(int64(t.maxLength))
	}
	if t.minLength > 0 {
		input.MinLength = new(int64(t.minLength))
	}
	switch len(t.patterns) {
	case 0:
	case 1:
		input.Pattern = new(t.patterns[0])
	default:
		var all strings.Builder
		for _, pattern := range t.patterns {
			all.WriteString("(?=(?:" + pattern + ")$)")
		}
		all.WriteString(".*")
		input.Pattern = new(all.String())
	}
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
	resolved.input.Clean = t.cleaner(isNullable(resolved.field.Type), t.password)
	resolved.input.Password = t.password
	resolved.input.CurrentPassword = t.currentPassword

	return component, []bind.Input{resolved.input}, err
}

// check returns what the input's setters ask of its column that the column
// can't give.
func (t *TextInput) check(column bind.Field) error {
	numeric := isNumber(column.Type)
	switch {
	case !numeric && (t.minValue != nil || t.maxValue != nil || t.step != nil):
		return fmt.Errorf("the %s field is text, which MinValue, MaxValue and Step can't bound: use MinLength and MaxLength", column.Column)
	case numeric && (t.inputType == schema.TextInputTypeEmail || t.inputType == schema.TextInputTypePassword || t.inputMode == schema.InputModeTel || t.inputMode == schema.InputModeURL || t.address):
		return fmt.Errorf("the %s field is a number, which Email, Password, Tel, URL, IP and UUID can't write", column.Column)
	case t.revealable && !t.password:
		return fmt.Errorf("the %s field reveals a password that it doesn't mask: call Password before Revealable", column.Column)
	case t.currentPassword && !t.password:
		return fmt.Errorf("the %s field takes the current password without masking it: call Password", column.Column)
	case !isNumber(column.Type) && len(t.numbersOnly) > 0:
		return fmt.Errorf("the %s field is text, which %s compares as a number: use it on a number's column", column.Column, strings.Join(t.numbersOnly, " and "))
	}

	return nil
}

// dehydrateText parses the input's text into a column that reads itself
// from text, such as a UUID, which holds its zero value for no text.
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

// patternRegex returns the regular expressions that a value of a mask's
// pattern matches: the browser's, which writes each literal character as
// \u{hex}, as a JavaScript pattern with the v flag reads it, and the
// server's, which writes it as Go's \x{hex}.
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
