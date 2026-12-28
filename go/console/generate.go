package console

import (
	"context"
	"fmt"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/console"
	"go.laravel.com/db"
	"go.laravel.com/schema"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/names"
)

type generated struct {
	fields  []string
	columns []string
	filters []string
	skipped []skippedColumn
	// The keys that no select writes, since the panel has no resource of the model that they name.
	unlisted []unlistedKey
}

type unlistedKey struct {
	column, model, field, filter string
}

// resources says of which models the panel has a resource, whose policy and query scope a select, its filter
// and a relation manager follow. The panel doesn't boot with one of another model.
type resources struct {
	dir    string
	models []string
}

// The panel gets a resource of each model of adding too.
func readResources(base, dir string, adding ...string) (resources, error) {
	lists, err := listedModels(filepath.Join(base, dir))
	if err != nil {
		return resources{}, err
	}
	for _, list := range lists {
		adding = append(adding, list.model)
	}

	return resources{dir, adding}, nil
}

func (r resources) have(model string) bool { return slices.Contains(r.models, model) }

func (r resources) command(name string, arguments ...string) string {
	command := "laravel make:" + name + " " + strings.Join(arguments, " ")
	if r.dir != panelDir {
		command += " --dir " + r.dir
	}

	return command
}

type skippedColumn struct {
	column string
	reason string
}

// The zero value is a table that can't be read.
type tableInfo struct {
	columns map[string]db.ColumnInfo
	// The columns that a unique index of their own holds.
	unique map[string]bool
}

// probe is the name that the generated functions give the model's zero value.
type probe string

func (p probe) field(name string) string { return "&" + string(p) + "." + name }

var (
	length    = regexp.MustCompile(`(?i)char[a-z ]*\((\d+)\)`)
	truthy    = regexp.MustCompile(`(?i)^'?(1|t|true)\b`)
	timeOfDay = regexp.MustCompile(`(?i)^time(\(\d\))?( without time zone)?$`)
	// The columns whose JSON document is a rich editor's, rather than a map's location or another shape.
	prose = []string{"body", "content", "description", "intro", "summary", "bio"}
)

// The most values of a list of enums that checkboxes show, past which a select does.
const maxCheckboxes = 6

// The database or the framework writes them, so a form leaves them out.
var unwritten = map[string]bool{"created_at": true, "updated_at": true, "deleted_at": true, "remember_token": true, "email_verified_at": true, "two_factor_confirmed_at": true}

// modelTable is the model's table, or the zero value once it said what the generated code goes without.
func modelTable(ctx context.Context, c *console.Console, name string, model modelStruct) tableInfo {
	table, err := readTable(ctx, model.table)
	if err != nil {
		c.Warnf("The fields of %s go without the lengths, the unique checks and the long text that its table would give: %s.", name, err)
	}

	return table
}

func readTable(ctx context.Context, table string) (tableInfo, error) {
	infos, err := schema.Columns(ctx, table)
	if err != nil {
		return tableInfo{}, fmt.Errorf("the %s table's columns can't be read: %w", table, err)
	}
	if len(infos) == 0 {
		return tableInfo{}, fmt.Errorf("the database has no %s table: run the migrations first", table)
	}
	read := tableInfo{columns: map[string]db.ColumnInfo{}, unique: map[string]bool{}}
	for _, info := range infos {
		read.columns[info.Name] = info
	}
	indexes, err := schema.Indexes(ctx, table)
	if err != nil {
		return tableInfo{}, fmt.Errorf("the %s table's indexes can't be read: %w", table, err)
	}
	for _, index := range indexes {
		if index.Unique && !index.Primary && len(index.Columns) == 1 {
			read.unique[index.Columns[0]] = true
		}
	}

	return read, nil
}

// The relation that a manager shows fills its filled columns in, its foreign key or its morph's type and
// key, so its form and its list leave them out.
func generate(models map[string]modelStruct, model modelStruct, table tableInfo, panel resources, p probe, filled ...string) generated {
	relations := map[string]modelField{}
	for _, field := range model.fields {
		if field.relation == "belongs_to" {
			relations[field.foreignKey] = field
		}
	}

	var out generated
	for _, field := range model.fields {
		info, ok := table.columns[field.column]
		if field.relation != "" || !ok && table.columns != nil || slices.Contains(filled, field.column) {
			continue
		}
		if field.column == "password" {
			out.skip(field, "a form would store what the user types, not its hash, so have the user set it with a password reset")
			continue
		}
		if field.hidden {
			if !unwritten[field.column] {
				out.skip(field, "the model keeps it out of JSON, and so out of the panel")
			}
			continue
		}
		ptr := p.field(field.name)
		if info.AutoIncrement || field.column == "id" {
			out.columns = append(out.columns, fmt.Sprintf("table.NewTextColumn(%s).Label(%q).Sortable()", ptr, "ID"))
			continue
		}
		var input, column, filter string
		// The panel refuses a form that leaves out a column that the model gives no default.
		given := field.hasDefault || strings.HasPrefix(field.goType, "*")
		required := !given || ok && !info.Nullable && info.Default == nil
		base := strings.TrimPrefix(field.goType, "*")
		value, isJSON := field.json()
		switch relation := relations[field.column]; {
		case relation.name != "":
			if title, ok := models[relation.goType].titleField(); ok {
				related := p.field(relation.name)
				input = fmt.Sprintf("form.NewSelect(%s).Relationship(%s, %s.%s).Searchable()", ptr, related, related, title.name)
				column = fmt.Sprintf("table.NewTextColumn(%s.%s).Label(%q)", related, title.name, str.UpperFirst(strings.Join(names.Words(relation.name), " ")))
				filter = fmt.Sprintf("table.NewRelationshipSelectFilter(%s, %s.%s).Searchable()", related, related, title.name)
				if !panel.have(relation.goType) {
					out.unlisted = append(out.unlisted, unlistedKey{field.column, relation.goType, input, filter})
					input, filter = fmt.Sprintf("form.NewTextInput(%s)", ptr), ""
				}
			} else {
				input = fmt.Sprintf("form.NewTextInput(%s)", ptr)
				column = fmt.Sprintf("table.NewTextColumn(%s).Sortable()", ptr)
			}
		case field.enum != nil && isJSON:
			required = false
			if len(field.enum.constants) > maxCheckboxes {
				input = fmt.Sprintf("form.NewSelect(%s).Multiple().%s", ptr, field.enum.options())
			} else {
				input = fmt.Sprintf("form.NewCheckboxList(%s).%s", ptr, field.enum.options())
			}
		case field.enum != nil:
			input = fmt.Sprintf("form.NewSelect(%s).%s", ptr, field.enum.options())
			column = fmt.Sprintf("table.NewTextColumn(%s).Badge().Sortable().%s", ptr, field.enum.labels())
			filter = fmt.Sprintf("table.NewSelectFilter(%s).%s", ptr, field.enum.options())
		case value == "[]string":
			required = false
			input = fmt.Sprintf("form.NewTagsInput(%s)", ptr)
			column = fmt.Sprintf("table.NewTextColumn(%s).Badge()", ptr)
		case value == "map[string]string" || value == "[][2]string":
			required = false
			input = fmt.Sprintf("form.NewKeyValue(%s)", ptr)
		case value == "map[string]any" && slices.Contains(prose, field.column):
			input = fmt.Sprintf("form.NewRichEditor(%s)", ptr)
		case field.goType == "bool":
			required = false
			input = fmt.Sprintf("form.NewCheckbox(%s)", ptr)
			switch {
			case info.Default != nil && truthy.MatchString(*info.Default):
				input += ".Default(true)"
			case !given:
				input += ".Default(false)"
			}
			column = fmt.Sprintf("table.NewIconColumn(%s).Boolean().Sortable()", ptr)
			filter = fmt.Sprintf("table.NewTernaryFilter(%s)", ptr)
		case base == "bool":
			input = fmt.Sprintf("form.NewSelect(%s).Boolean()", ptr)
			column = fmt.Sprintf("table.NewIconColumn(%s).Boolean().Sortable()", ptr)
		case base == "time.Time":
			input = fmt.Sprintf("form.NewDateTimePicker(%s)", ptr)
			column = fmt.Sprintf("table.NewTextColumn(%s).DateTime().Sortable()", ptr)
		case base == "date.Date":
			input = fmt.Sprintf("form.NewDatePicker(%s)", ptr)
			column = fmt.Sprintf("table.NewTextColumn(%s).Date().Sortable()", ptr)
		case base == "string" && timeOfDay.MatchString(info.Type):
			input = fmt.Sprintf("form.NewTimePicker(%s)", ptr)
			column = fmt.Sprintf("table.NewTextColumn(%s).Sortable()", ptr)
		case base == "string":
			input, column = textField(ptr, field.column, info)
		case isInteger(base):
			input = fmt.Sprintf("form.NewTextInput(%s)", ptr)
			column = fmt.Sprintf("table.NewTextColumn(%s).Numeric(0).Sortable()", ptr)
		case base == "float32" || base == "float64" || base == "numeric.Decimal":
			input = fmt.Sprintf("form.NewTextInput(%s)", ptr)
			column = fmt.Sprintf("table.NewTextColumn(%s).Numeric(2).Sortable()", ptr)
		default:
			out.skip(field, unedited(models, field))
			continue
		}
		if unwritten[field.column] {
			out.columns = append(out.columns, column+".ToggleableHiddenByDefault()")
			continue
		}
		if required {
			input += ".Required()"
		}
		if table.unique[field.column] {
			input += ".Unique()"
		}
		out.fields = append(out.fields, input)
		if column != "" {
			out.columns = append(out.columns, column)
		}
		if filter != "" {
			out.filters = append(out.filters, filter)
		}
	}

	return out
}

func (g *generated) report(c *console.Console, model string, panel resources) {
	for _, skipped := range g.skipped {
		c.Warnf("The %s column of %s is left out: %s.", skipped.column, model, skipped.reason)
	}
	for _, key := range g.unlisted {
		c.Warnf("The panel has no resource of %s, so the form takes %s as it is typed. Run `%s`, then write `%s` in its place and `%s` among the filters.", key.model, key.column, panel.command("halogen-resource", key.model), key.field, key.filter)
	}
}

func (g *generated) skip(field modelField, reason string) {
	g.skipped = append(g.skipped, skippedColumn{field.column, reason})
}

func unedited(models map[string]modelStruct, field modelField) string {
	value, isJSON := field.json()
	element, isList := strings.CutPrefix(value, "[]")
	if _, isStruct := models[element]; isList && isStruct {
		return fmt.Sprintf("the generator writes no field for a list of %s, so add one by hand, such as a Repeater of its fields", element)
	}
	if isJSON {
		return fmt.Sprintf("the generator writes no field for JSON of the type %s, so add one by hand", value)
	}

	return "no field of Halogen's edits its type, " + field.goType + ", so add one by hand if you need it"
}

func textField(ptr, column string, info db.ColumnInfo) (input, tableColumn string) {
	kind := strings.ToLower(info.Type)
	if strings.Contains(kind, "text") && !strings.Contains(kind, "char") {
		return fmt.Sprintf("form.NewTextarea(%s)", ptr), ""
	}
	input = fmt.Sprintf("form.NewTextInput(%s)", ptr)
	if column == "email" {
		input += ".Email()"
	}
	if match := length.FindStringSubmatch(kind); match != nil {
		if n, err := strconv.Atoi(match[1]); err == nil {
			input += fmt.Sprintf(".MaxLength(%d)", n)
		}
	}

	return input, fmt.Sprintf("table.NewTextColumn(%s).Searchable().Sortable()", ptr)
}

// The setter that gives a select, a checkbox list or a filter each of the enum's values.
func (e *enum) options() string {
	if e.labelled {
		return call("EnumOptions", e.each(func(constant, _ string) string { return constant }))
	}

	return call("Options", e.each(func(constant, label string) string {
		return fmt.Sprintf("form.Option(string(%s), %q)", constant, label)
	}))
}

func (e *enum) labels() string {
	if e.labelled {
		return call("EnumLabels", e.each(func(constant, _ string) string { return constant }))
	}

	return call("Labels", e.each(func(constant, label string) string {
		return fmt.Sprintf("table.ValueLabel(%s, %q)", constant, label)
	}))
}

// What write returns for each constant and the words of its name, "In transit" for StatusInTransit.
func (e *enum) each(write func(constant, label string) string) []string {
	out := make([]string, len(e.constants))
	for i, constant := range e.constants {
		words := names.Words(strings.TrimPrefix(constant, e.name))
		out[i] = write("models."+constant, str.UpperFirst(strings.Join(words, " ")))
	}

	return out
}

// Arguments that a line can't hold take one each, which gofmt keeps.
func call(setter string, args []string) string {
	if inline := setter + "(" + strings.Join(args, ", ") + ")"; len(inline) <= 100 {
		return inline
	}

	return setter + "(\n" + strings.Join(args, ",\n") + ",\n)"
}

func isInteger(name string) bool {
	switch name {
	case "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32", "uint64":
		return true
	}

	return false
}
