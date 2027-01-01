package bind

import (
	"encoding/json/v2"
	"regexp"
	"slices"
	"strings"
	"time"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

// CellRefusal is why a cell fails its row, by the message's key, with the
// text that it refuses.
type CellRefusal struct {
	Key, Value string
	// Currency is the one that Value is no amount of.
	Currency string
}

func (r *CellRefusal) Error() string { return "halogen: the import refuses the cell: " + r.Key }

// FormFields returns the fields of components, and of the layouts in them,
// by name.
func FormFields(components []schema.Component) map[string]schema.Component {
	fields := map[string]schema.Component{}
	var walk func(components []schema.Component)
	walk = func(components []schema.Component) {
		for _, component := range components {
			if name := FieldOf(component); name != "" {
				if _, ok := fields[name]; !ok {
					fields[name] = component
				}
				continue
			}
			var children []schema.Component
			if json.Unmarshal(component.Props["children"], &children) == nil {
				walk(children)
			}
		}
	}
	walk(components)

	return fields
}

// CellText returns what text, a cell of a file, stands for in field, its form
// field: an amount in the minor unit of its currency, a time in UTC, whose
// text is in zone where neither it nor the field has one, and the value of an
// option by its label. Any other text stays as it is, for the field's rules.
// conformance/vectors/imports.json has the cases.
func CellText(field schema.Component, text string, zone *time.Location) (string, error) {
	switch field.Component {
	case "TextInput":
		var input struct {
			Currency   string `json:"currency"`
			MinorUnits bool   `json:"minorUnits"`
		}
		if err := readProps(field, &input); err != nil || !input.MinorUnits {
			return text, err
		}
		amount, ok := codes.InMinorUnits(text, input.Currency)
		if !ok {
			return "", &CellRefusal{Key: "imports.row.not_an_amount", Value: text, Currency: input.Currency}
		}
		return amount, nil
	case "DateTimePicker":
		return timeText(field, text, zone)
	default:
		return optionText(field, text)
	}
}

func readProps(field schema.Component, into any) error {
	encoded, err := json.Marshal(field.Props)
	if err != nil {
		return err
	}

	return json.Unmarshal(encoded, into)
}

var cellTime = regexp.MustCompile(`^(\d{4}-\d\d-\d\d)(?:[T ](\d\d:\d\d)(:\d\d)?(Z|[+-]\d\d:\d\d)?)?$`)

func timeText(field schema.Component, text string, zone *time.Location) (string, error) {
	var picker struct {
		Timezone        string `json:"timezone"`
		WithoutTime     bool   `json:"withoutTime"`
		WithoutTimezone bool   `json:"withoutTimezone"`
	}
	if err := readProps(field, &picker); err != nil || picker.WithoutTime {
		return text, err
	}
	parts := cellTime.FindStringSubmatch(text)
	if parts == nil || picker.WithoutTimezone && parts[4] != "" {
		return text, nil
	}
	clock, seconds := parts[2], parts[3]
	if clock == "" {
		clock = "00:00"
	}
	if seconds == "" {
		seconds = ":00"
	}
	const wall = "2006-01-02T15:04:05"
	written := parts[1] + "T" + clock + seconds
	read, err := time.Parse(wall, written)
	if err != nil {
		return text, nil //nolint:nilerr // The field's rules refuse a day that no month has.
	}
	if picker.WithoutTimezone {
		return written, nil
	}
	if parts[4] != "" {
		at, err := time.Parse(time.RFC3339, written+parts[4])
		if err != nil {
			return text, nil //nolint:nilerr // Nor is an offset past a day one that they take.
		}
		return at.UTC().Format(time.RFC3339), nil
	}
	if picker.Timezone != "" {
		own, err := i18n.LoadZone(picker.Timezone)
		if err != nil {
			return "", err
		}
		zone = own
	}

	return localize.At(read, zone).UTC().Format(time.RFC3339), nil
}

func optionText(field schema.Component, text string) (string, error) {
	var options []schema.SelectOption
	var groups []schema.OptionGroup
	for prop, into := range map[string]any{"options": &options, "optionGroups": &groups} {
		// A host's field may name something else so.
		if value, ok := field.Props[prop]; ok && json.Unmarshal(value, into) != nil {
			return text, nil
		}
	}
	for _, group := range groups {
		options = append(options, group.Options...)
	}
	var values []string
	for _, option := range options {
		if option.Value == text {
			return text, nil
		}
		if strings.EqualFold(strings.TrimSpace(option.Label), text) && !slices.Contains(values, option.Value) {
			values = append(values, option.Value)
		}
	}
	switch len(values) {
	case 0:
		return text, nil
	case 1:
		return values[0], nil
	default:
		return "", &CellRefusal{Key: "imports.row.several_options", Value: text}
	}
}

// booleanText returns the JSON of the boolean that text says in any case, and
// text for one that says none.
func booleanText(text string) string {
	switch strings.ToLower(text) {
	case "true", "1", "yes", "on":
		return "true"
	case "false", "0", "no", "off":
		return "false"
	default:
		return text
	}
}
