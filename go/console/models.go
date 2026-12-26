package console

import (
	"cmp"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/str"
)

type modelStruct struct {
	table  string
	fields []modelField
}

type modelField struct {
	name       string
	column     string
	goType     string
	relation   string
	foreignKey string
	// The morph_to relation of the related model that a morph_many names, whose type and key columns
	// it fills, such as commentable.
	morph string
	// The database fills the column when an insert leaves it out.
	hasDefault bool
	// The model keeps the field out of JSON, which the panel's values travel as.
	hidden bool
	// The enum that the column holds, or a list of.
	enum *enum
}

type enum struct {
	name      string
	constants []string
	// Its Label method words each value, as EnumOptions asks of it.
	labelled bool
}

// Whether a relation manager shows the field's records.
func (f modelField) isManaged() bool {
	switch f.relation {
	case "has_many", "has_many_through", "morph_many", "belongs_to_many", "morph_to_many", "morphed_by_many":
		return true
	}

	return false
}

// Whether the field's records link to the model through a join table, which a manager attaches to and
// detaches from.
func (f modelField) isJoined() bool {
	return f.relation == "belongs_to_many" || f.relation == "morph_to_many" || f.relation == "morphed_by_many"
}

// The related model's columns that the relation fills in: its foreign key, or its morph's type and key.
func (f modelField) filled() []string {
	if f.morph != "" {
		return []string{f.morph + "_type", f.morph + "_id"}
	}
	if f.foreignKey != "" {
		return []string{f.foreignKey}
	}

	return nil
}

// The element of a db.JSON column's value, and false for a column of another type.
func (f modelField) json() (value string, ok bool) {
	value, ok = strings.CutPrefix(strings.TrimPrefix(f.goType, "*"), "db.JSON[")

	return strings.TrimSuffix(value, "]"), ok
}

// The column that names a record, and false for a model without one.
func (m modelStruct) titleField() (modelField, bool) {
	for _, title := range []string{"name", "title"} {
		for _, field := range m.fields {
			if field.column == title && field.relation == "" {
				return field, true
			}
		}
	}

	return modelField{}, false
}

// A table is the TableName method's, or else the struct's name in snake case and plural, as Laravel Go names it.
func readModels(dir string) (map[string]modelStruct, error) {
	entries, err := os.ReadDir(dir)
	if err != nil {
		return nil, fmt.Errorf("the models package can't be read: %w", err)
	}
	set := token.NewFileSet()
	models := map[string]modelStruct{}
	tables := map[string]string{}
	enums := map[string]*enum{}
	declared := func(name string) *enum {
		if enums[name] == nil {
			enums[name] = &enum{name: name}
		}

		return enums[name]
	}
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
					switch spec := spec.(type) {
					case *ast.TypeSpec:
						if fields, ok := spec.Type.(*ast.StructType); ok {
							models[spec.Name.Name] = modelStruct{fields: readFields(spec.Name.Name, fields)}
						}
					case *ast.ValueSpec:
						if name, constants := textConstants(decl, spec); len(constants) > 0 {
							enum := declared(name)
							enum.constants = append(enum.constants, constants...)
						}
					}
				}
			case *ast.FuncDecl:
				if name, table, ok := tableName(decl); ok {
					tables[name] = table
				}
				if name, ok := labelled(decl); ok {
					declared(name).labelled = true
				}
			}
		}
	}
	for name, model := range models {
		model.table = cmp.Or(tables[name], str.Plural(str.Snake(name)))
		for i, field := range model.fields {
			held := strings.TrimPrefix(field.goType, "*")
			if value, ok := field.json(); ok {
				element, isList := strings.CutPrefix(value, "[]")
				if !isList {
					continue
				}
				held = element
			}
			if enum := enums[held]; enum != nil && len(enum.constants) > 0 {
				model.fields[i].enum = enum
			}
		}
		models[name] = model
	}

	return models, nil
}

// A column is the db tag's name, or else the field's in snake case, as Laravel Go maps them.
func readFields(model string, fields *ast.StructType) []modelField {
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
				switch kind {
				case "belongs_to":
					read.foreignKey = read.column + "_id"
				case "has_many":
					read.foreignKey = db.ColumnName(model) + "_id"
				}
				for option := range strings.SplitSeq(options, ",") {
					switch key, value, _ := strings.Cut(option, "="); {
					case key == "foreign_key":
						read.foreignKey = value
					case key == "name" && kind == "morph_many":
						read.morph = value
					}
				}
			}
			out = append(out, read)
		}
	}

	return out
}

// The exported constants of spec that give a type of the package a text, such as StatusDraft Status = "draft".
func textConstants(decl *ast.GenDecl, spec *ast.ValueSpec) (enum string, constants []string) {
	typed, ok := spec.Type.(*ast.Ident)
	if decl.Tok != token.CONST || !ok || typed.Name == "string" {
		return "", nil
	}
	for i, name := range spec.Names {
		if i >= len(spec.Values) || !name.IsExported() {
			continue
		}
		if value, ok := spec.Values[i].(*ast.BasicLit); ok && value.Kind == token.STRING {
			constants = append(constants, name.Name)
		}
	}

	return typed.Name, constants
}

func labelled(decl *ast.FuncDecl) (enum string, ok bool) {
	if decl.Name.Name != "Label" || decl.Recv == nil || len(decl.Recv.List) != 1 || decl.Type.Params.NumFields() != 0 || decl.Type.Results.NumFields() != 1 {
		return "", false
	}
	receiver, byValue := decl.Recv.List[0].Type.(*ast.Ident)
	if !byValue {
		return "", false
	}
	words := types.ExprString(decl.Type.Results.List[0].Type)

	return receiver.Name, words == "string" || words == "i18n.Label"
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
