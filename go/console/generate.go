package console

import (
	"context"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/schema"
	"go.laravel.com/str"
)

// generated is what --generate writes into a resource: its form's fields
// and its table's columns, as Go expressions over the probe p, and the
// columns that it leaves out.
type generated struct {
	fields  []string
	columns []string
	skipped []skippedColumn
	// relations are the model's has_many and belongs_to_many relations,
	// each of which a relation manager lists.
	relations []string
	// schema is whether a field names a value of the schema package, as a
	// password's RequiredOn(schema.OperationCreate) does.
	schema bool
}

type skippedColumn struct {
	column string
	goType string
}

// modelField is a field of a model's struct, as its source declares it.
type modelField struct {
	name   string
	column string
	goType string
	// relation is a relationship's kind, from its model tag, and foreignKey
	// a belongs_to's column.
	relation   string
	foreignKey string
	// hasDefault is a column tagged db:",default", which the database fills
	// when an insert leaves it out.
	hasDefault bool
}

// modelStruct is a model's struct, as its source declares it.
type modelStruct struct {
	table  string
	fields []modelField
}

// length reads a column type's length, as varchar(255) or character
// varying(255) declare it.
var length = regexp.MustCompile(`(?i)char[a-z ]*\((\d+)\)`)

// unwritten are the columns that the database or the framework writes,
// which a form leaves out.
var unwritten = map[string]bool{"created_at": true, "updated_at": true, "deleted_at": true, "remember_token": true, "email_verified_at": true}

// generate returns the fields and columns of the model named name, which
// the models directory dir declares, over its table's columns in the
// database on ctx.
func generate(ctx context.Context, dir, name string) (generated, error) {
	models, err := readModels(dir)
	if err != nil {
		return generated{}, err
	}
	model, ok := models[name]
	if !ok {
		return generated{}, fmt.Errorf("the models package declares no %s struct", name)
	}
	infos, err := schema.Columns(ctx, model.table)
	if err != nil {
		return generated{}, fmt.Errorf("the %s table's columns can't be read: %w", model.table, err)
	}
	if len(infos) == 0 {
		return generated{}, fmt.Errorf("the database has no %s table: run the migrations first", model.table)
	}
	columns := map[string]db.ColumnInfo{}
	for _, info := range infos {
		columns[info.Name] = info
	}
	indexes, err := schema.Indexes(ctx, model.table)
	if err != nil {
		return generated{}, fmt.Errorf("the %s table's indexes can't be read: %w", model.table, err)
	}
	// A unique index on one column makes its field refuse another record's
	// value.
	unique := map[string]bool{}
	for _, index := range indexes {
		if index.Unique && !index.Primary && len(index.Columns) == 1 {
			unique[index.Columns[0]] = true
		}
	}
	relations := map[string]modelField{}
	for _, field := range model.fields {
		if field.relation == "belongs_to" {
			relations[field.foreignKey] = field
		}
	}

	var out generated
	for _, field := range model.fields {
		if field.relation == "has_many" || field.relation == "belongs_to_many" {
			out.relations = append(out.relations, field.name)
		}
		info, ok := columns[field.column]
		if field.relation != "" || !ok {
			continue
		}
		p := "&p." + field.name
		required := !info.Nullable && info.Default == nil && !info.AutoIncrement
		base := strings.TrimPrefix(field.goType, "*")
		var input, column string
		switch {
		case info.AutoIncrement:
			out.columns = append(out.columns, fmt.Sprintf("table.NewTextColumn(%s).Label(%q).Sortable()", p, "ID"))
			continue
		case relations[field.column].name != "":
			relation := relations[field.column]
			if title := titleColumn(models[relation.goType]); title != "" {
				input = fmt.Sprintf("form.NewSelect(%s).Relationship(&p.%s, %q).Searchable()", p, relation.name, title)
			} else {
				input = fmt.Sprintf("form.NewTextInput(%s)", p)
			}
			column = fmt.Sprintf("table.NewTextColumn(%s).Sortable()", p)
		case base == "bool" && field.goType == "bool":
			input = fmt.Sprintf("form.NewToggle(%s)", p)
			column = fmt.Sprintf("table.NewIconColumn(%s).Boolean().Sortable()", p)
			required = false
		case base == "bool":
			input = fmt.Sprintf("form.NewSelect(%s).Boolean()", p)
			column = fmt.Sprintf("table.NewIconColumn(%s).Boolean().Sortable()", p)
		case base == "time.Time":
			input = fmt.Sprintf("form.NewDateTimePicker(%s)", p)
			column = fmt.Sprintf("table.NewTextColumn(%s).DateTime().Sortable()", p)
		case base == "date.Date":
			input = fmt.Sprintf("form.NewDatePicker(%s)", p)
			column = fmt.Sprintf("table.NewTextColumn(%s).Date().Sortable()", p)
		case base == "string":
			input, column = textField(p, field.column, info)
		case isNumber(base):
			input = fmt.Sprintf("form.NewTextInput(%s)", p)
			column = fmt.Sprintf("table.NewTextColumn(%s).Sortable()", p)
		default:
			out.skipped = append(out.skipped, skippedColumn{column: field.column, goType: field.goType})
			continue
		}
		if unwritten[field.column] {
			out.columns = append(out.columns, column+".ToggleableHiddenByDefault()")
			continue
		}
		switch {
		case field.column == "password":
			input += ".RequiredOn(schema.OperationCreate)"
			out.schema = true
		case required:
			input += ".Required()"
		}
		if unique[field.column] && field.column != "password" {
			input += ".Unique()"
		}
		out.fields = append(out.fields, input)
		if column != "" {
			out.columns = append(out.columns, column)
		}
	}

	return out, nil
}

// textField returns the input and the column of a text column: a textarea
// for long text, which the table leaves out, and otherwise a text input
// bounded by the column's length.
func textField(p, column string, info db.ColumnInfo) (input, tableColumn string) {
	kind := strings.ToLower(info.Type)
	if strings.Contains(kind, "text") && !strings.Contains(kind, "char") {
		return fmt.Sprintf("form.NewTextarea(%s)", p), ""
	}
	input = fmt.Sprintf("form.NewTextInput(%s)", p)
	switch column {
	case "email":
		input += ".Email()"
	case "password":
		return input + ".Password().Revealable()", ""
	}
	if match := length.FindStringSubmatch(kind); match != nil {
		if n, err := strconv.Atoi(match[1]); err == nil {
			input += fmt.Sprintf(".MaxLength(%d)", n)
		}
	}

	return input, fmt.Sprintf("table.NewTextColumn(%s).Searchable().Sortable()", p)
}

// isNumber reports whether a field of the Go type name holds a number.
func isNumber(name string) bool {
	switch name {
	case "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32", "uint64", "float32", "float64", "numeric.Decimal":
		return true
	}

	return false
}

// titleColumn returns the column that shows a related model's records, its
// name or else its title, or nothing when it has neither.
func titleColumn(model modelStruct) string {
	for _, title := range []string{"name", "title"} {
		for _, field := range model.fields {
			if field.column == title && field.relation == "" {
				return title
			}
		}
	}

	return ""
}

// readModels parses the models package in dir and returns its structs by
// name, with each struct's table: the string that its TableName method
// returns, or else its name in snake case and plural, as Laravel for Go
// names a model's table.
func readModels(dir string) (map[string]modelStruct, error) {
	entries, err := os.ReadDir(dir)
	if err != nil {
		return nil, fmt.Errorf("the models package can't be read: %w", err)
	}
	set := token.NewFileSet()
	models := map[string]modelStruct{}
	tables := map[string]string{}
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".go") || strings.HasSuffix(entry.Name(), "_test.go") {
			continue
		}
		file, err := parser.ParseFile(set, filepath.Join(dir, entry.Name()), nil, parser.SkipObjectResolution)
		if err != nil {
			return nil, fmt.Errorf("the models package can't be read: %w", err)
		}
		for _, decl := range file.Decls {
			switch decl := decl.(type) {
			case *ast.GenDecl:
				for _, spec := range decl.Specs {
					if spec, ok := spec.(*ast.TypeSpec); ok {
						if fields, ok := spec.Type.(*ast.StructType); ok {
							models[spec.Name.Name] = modelStruct{fields: readFields(fields)}
						}
					}
				}
			case *ast.FuncDecl:
				if name, table, ok := tableName(decl); ok {
					tables[name] = table
				}
			}
		}
	}
	for name, model := range models {
		model.table = tables[name]
		if model.table == "" {
			model.table = str.Plural(str.Snake(name))
		}
		models[name] = model
	}

	return models, nil
}

// readFields returns a struct's exported, named fields with their columns
// as Laravel for Go maps them: a db tag's name, or the field's name in snake
// case. A field tagged db:"-" isn't a column.
func readFields(fields *ast.StructType) []modelField {
	var out []modelField
	for _, field := range fields.Fields.List {
		var tag reflect.StructTag
		if field.Tag != nil {
			if unquoted, err := strconv.Unquote(field.Tag.Value); err == nil {
				tag = reflect.StructTag(unquoted)
			}
		}
		goType := types.ExprString(field.Type)
		for _, name := range field.Names {
			if !name.IsExported() {
				continue
			}
			read := modelField{name: name.Name, column: db.ColumnName(name.Name), goType: goType}
			if dbTag, ok := tag.Lookup("db"); ok {
				column, options, _ := strings.Cut(dbTag, ",")
				if column == "-" {
					continue
				}
				read.hasDefault = slices.Contains(strings.Split(options, ","), "default")
				if column != "" {
					read.column = column
				}
			}
			if kind, ok := tag.Lookup("model"); ok {
				kind, options, _ := strings.Cut(kind, ",")
				read.relation = kind
				read.goType = strings.TrimLeft(goType, "*[]")
				if kind == "belongs_to" {
					read.foreignKey = read.column + "_id"
					for option := range strings.SplitSeq(options, ",") {
						if key, value, _ := strings.Cut(option, "="); key == "foreign_key" {
							read.foreignKey = value
						}
					}
				}
			}
			out = append(out, read)
		}
	}

	return out
}

// tableName returns the model and the table of a TableName method that
// returns a string literal.
func tableName(decl *ast.FuncDecl) (model, table string, ok bool) {
	if decl.Name.Name != "TableName" || decl.Recv == nil || len(decl.Recv.List) != 1 || decl.Body == nil || len(decl.Body.List) != 1 {
		return "", "", false
	}
	ret, isReturn := decl.Body.List[0].(*ast.ReturnStmt)
	if !isReturn || len(ret.Results) != 1 {
		return "", "", false
	}
	literal, isLiteral := ret.Results[0].(*ast.BasicLit)
	if !isLiteral || literal.Kind != token.STRING {
		return "", "", false
	}
	table, err := strconv.Unquote(literal.Value)
	if err != nil {
		return "", "", false
	}

	return strings.TrimLeft(types.ExprString(decl.Recv.List[0].Type), "*"), table, true
}
