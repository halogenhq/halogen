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

type generated struct {
	fields    []string
	columns   []string
	skipped   []skippedColumn
	relations []string
}

type skippedColumn struct {
	column string
	reason string
}

type modelField struct {
	name       string
	column     string
	goType     string
	relation   string
	foreignKey string
	// The database fills the column when an insert leaves it out.
	hasDefault bool
	// The model keeps the field out of JSON, which the panel's values travel as.
	hidden bool
}

type modelStruct struct {
	table  string
	fields []modelField
}

var length = regexp.MustCompile(`(?i)char[a-z ]*\((\d+)\)`)

// The database or the framework writes them, so a form leaves them out.
var unwritten = map[string]bool{"created_at": true, "updated_at": true, "deleted_at": true, "remember_token": true, "email_verified_at": true}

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

	return generateFrom(models, model, columns, unique), nil
}

func generateFrom(models map[string]modelStruct, model modelStruct, columns map[string]db.ColumnInfo, unique map[string]bool) generated {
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
		if field.column == "password" {
			out.skipped = append(out.skipped, skippedColumn{field.column, "a form would store what the user types, not its hash, so have the user set it with a password reset"})
			continue
		}
		if field.hidden {
			if !unwritten[field.column] {
				out.skipped = append(out.skipped, skippedColumn{field.column, "the model keeps it out of JSON, and so out of the panel"})
			}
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
			out.skipped = append(out.skipped, skippedColumn{field.column, "no field of Halogen's edits its type, " + field.goType + ", yet"})
			continue
		}
		if unwritten[field.column] {
			out.columns = append(out.columns, column+".ToggleableHiddenByDefault()")
			continue
		}
		if required {
			input += ".Required()"
		}
		if unique[field.column] {
			input += ".Unique()"
		}
		out.fields = append(out.fields, input)
		if column != "" {
			out.columns = append(out.columns, column)
		}
	}

	return out
}

func textField(p, column string, info db.ColumnInfo) (input, tableColumn string) {
	kind := strings.ToLower(info.Type)
	if strings.Contains(kind, "text") && !strings.Contains(kind, "char") {
		return fmt.Sprintf("form.NewTextarea(%s)", p), ""
	}
	input = fmt.Sprintf("form.NewTextInput(%s)", p)
	if column == "email" {
		input += ".Email()"
	}
	if match := length.FindStringSubmatch(kind); match != nil {
		if n, err := strconv.Atoi(match[1]); err == nil {
			input += fmt.Sprintf(".MaxLength(%d)", n)
		}
	}

	return input, fmt.Sprintf("table.NewTextColumn(%s).Searchable().Sortable()", p)
}

func isNumber(name string) bool {
	switch name {
	case "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32", "uint64", "float32", "float64", "numeric.Decimal":
		return true
	}

	return false
}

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

// A table is the TableName method's, or else the struct's name in snake case and plural, as Laravel for Go names it.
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

// A column is the db tag's name, or else the field's in snake case, as Laravel for Go maps them.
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
			read := modelField{name: name.Name, column: db.ColumnName(name.Name), goType: goType, hidden: tag.Get("json") == "-"}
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
